use crepuscularity_core::TemplateContext;
use crepuscularity_native::{
    emit_imba_component, emit_moonshine_component, emit_moonshine_dom_component,
    emit_moonshine_ssr_component, emit_solid_component, emit_svelte_component, emit_vue_component,
    generate_native_source, render_template_to_ir, LabelPart, NativeCodegenTarget, ViewIr,
    ViewNode,
};

#[test]
fn lowering_preserves_mixed_label_parts_and_old_json() {
    let ir = render_template_to_ir(
        "for row in rows\n  button @click=choose \"Open {row.label}\"\nbutton \"Static\"",
        &TemplateContext::new(),
    )
    .unwrap();
    let json = serde_json::to_value(&ir).unwrap();
    assert_eq!(json["root"][0]["itemBody"][0]["label"], "Open ");
    assert_eq!(
        json["root"][0]["itemBody"][0]["labelParts"],
        serde_json::json!([
            {"kind":"literal","value":"Open "}, {"kind":"expr","value":"row.label"}
        ])
    );
    assert!(json["root"][1].get("labelParts").is_none());
    let old: ViewIr = serde_json::from_value(serde_json::json!({"version":ir.version,"root":[{"kind":"button","label":"Literal {name}"}]})).unwrap();
    assert!(serde_json::to_value(old).unwrap()["root"][0]
        .get("labelParts")
        .is_none());
}

#[test]
fn all_framework_emitters_resolve_label_parts_in_loop_scope() {
    let mut ir = render_template_to_ir(
        "for row in rows\n  button @click=choose \"Open {row.label}\"",
        &TemplateContext::new(),
    )
    .unwrap();
    if let ViewNode::ForEach { item_body, .. } = &mut ir.root[0] {
        if let ViewNode::Button { label_parts, .. } = &mut item_body[0] {
            label_parts.push(LabelPart::Literal("{literal}".into()));
        }
    }
    for output in [
        emit_moonshine_component(&ir, "Labels"),
        emit_solid_component(&ir, "Labels"),
        emit_svelte_component(&ir),
        emit_vue_component(&ir),
    ] {
        let output = output.replace("&quot;", "\"");
        assert!(
            output.contains("__crepusText(_crepusItem0?.label)"),
            "{output}"
        );
        assert!(output.contains(r"\u007bliteral\u007d"), "{output}");
    }
}

#[test]
fn web_button_text_keeps_document_outer_and_inner_rows_distinct() {
    let files = std::collections::HashMap::from([
        (
            "main.crepus".into(),
            concat!(
                "$: let account = row\n",
                "for row in rows\n",
                "  include card.crepus owner={account} outer={row}",
            )
            .into(),
        ),
        (
            "card.crepus".into(),
            concat!(
                "for row in others\n",
                "  button\n",
                "    {owner.caption}\n",
                "    span \"{outer.title}\"\n",
                "    {row.tag}",
            )
            .into(),
        ),
    ]);
    let mut ctx = TemplateContext::new();
    ctx.set("row", "Document");
    let ir = crepuscularity_native::render_from_files(&files, "main.crepus", &ctx).unwrap();
    let imba = emit_imba_component(&ir).unwrap();

    // Check declarations as well as reads: the inner loop must not redeclare the outer alias.
    let indexed: &[&str] = &["_crepusItem0, _crepusIndex0", "_crepusItem1, _crepusIndex1"];
    let dom: &[&str] = &[
        "children: (_crepusItem0: any)",
        "children: (_crepusItem1: any)",
    ];
    let imba_calls: &[&str] = &[
        "for _crepusItem0 in",
        "for _crepusItem1 in",
        "bindings.e2(scope)",
        "bindings.e3(scope,_crepusItem0)",
        "bindings.e4(scope,_crepusItem0,_crepusItem1)",
    ];
    for (output, declarations, scope) in [
        (emit_vue_component(&ir), indexed, "scope"),
        (emit_svelte_component(&ir), indexed, "scope"),
        (emit_solid_component(&ir, "Labels"), indexed, "scope()"),
        (emit_moonshine_component(&ir, "Labels"), indexed, "scope"),
        (
            emit_moonshine_dom_component(&ir, "Labels").unwrap(),
            dom,
            "scope()",
        ),
        (
            emit_moonshine_ssr_component(&ir, "Labels").unwrap(),
            dom,
            "scope()",
        ),
        (imba.source + &imba.bindings, imba_calls, "scope"),
    ] {
        let document = format!("__crepusText({scope}.row?.caption)");
        let mut rest = output.as_str();
        for expected in declarations.iter().copied().chain([
            document.as_str(),
            "__crepusText(_crepusItem0?.title)",
            "__crepusText(_crepusItem1?.tag)",
        ]) {
            let Some((_, tail)) = rest.split_once(expected) else {
                panic!("missing or out of order: {expected}\n{output}");
            };
            rest = tail;
        }
    }
}

#[test]
fn web_buttons_keep_conditional_content_and_text_only_labels() {
    let ir = render_template_to_ir(
        "button @click=pick\n  if {visible}\n    span \"Pick now\"\nbutton \"Cancel\"",
        &TemplateContext::new(),
    )
    .unwrap();
    let imba = emit_imba_component(&ir).unwrap();
    for output in [
        emit_moonshine_component(&ir, "Labels"),
        emit_moonshine_dom_component(&ir, "Labels").unwrap(),
        emit_moonshine_ssr_component(&ir, "Labels").unwrap(),
        emit_solid_component(&ir, "Labels"),
        emit_svelte_component(&ir),
        emit_vue_component(&ir),
        imba.source + &imba.bindings,
    ] {
        assert!(output.contains("visible"), "{output}");
        assert_eq!(output.matches("Pick now").count(), 1, "{output}");
        assert_eq!(output.matches("Cancel").count(), 1, "{output}");
        assert!(output.contains("pick"), "{output}");
    }
}

#[test]
fn native_actions_preserve_json_and_only_interpolate_binding_paths() {
    let mut ir = render_template_to_ir("button \"Sync\"", &TemplateContext::new()).unwrap();
    for action in [
        r#"{"action":"sync"}"#,
        r#" {"kind":"sync","payload":{"msg":"{item.id}","args":[{},"{next}"]}} "#,
        "{}",
        "literal:{a + b}",
        "choose:{}:{item.id}",
    ] {
        let ViewNode::Button { on_click, .. } = &mut ir.root[0] else {
            panic!("expected a button");
        };
        *on_click = Some(action.into());
        for target in [NativeCodegenTarget::SwiftUi, NativeCodegenTarget::Compose] {
            let output = generate_native_source(&ir, target, "Actions");
            if action == "choose:{}:{item.id}" {
                assert!(output.contains(r#"perform("choose:{}:" + "#), "{output}");
                assert!(output.contains(r#".text("item.id""#), "{output}");
            } else {
                let literal = serde_json::to_string(action).unwrap();
                assert!(output.contains(&format!("perform({literal})")), "{output}");
            }
        }
    }
}

#[test]
fn native_generators_read_dynamic_label_expressions() {
    let ir = render_template_to_ir(
        "for row in rows\n  button @click=choose \"Open {row.label}\"\n  button\n    {row.name}",
        &TemplateContext::new(),
    )
    .unwrap();
    for target in [NativeCodegenTarget::SwiftUi, NativeCodegenTarget::Compose] {
        let output = generate_native_source(&ir, target, "Labels");
        assert!(output.contains("\"Open \" + "), "{output}");
        assert!(output.contains(".text(\"row.label\""), "{output}");
        assert!(output.contains(".text(\"row.name\""), "{output}");
    }
}

#[test]
fn label_metadata_changes_trigger_node_replacement() {
    let old = render_template_to_ir("button \"{first}\"", &TemplateContext::new()).unwrap();
    let new = render_template_to_ir("button \"{second}\"", &TemplateContext::new()).unwrap();
    let mut patched = old.clone();
    let changes = crepuscularity_native::mutations::diff_ir(&old, &new);
    assert_eq!(changes.len(), 1);
    crepuscularity_native::mutations::apply_mutations(&mut patched, &changes).unwrap();
    assert_eq!(patched, new);
}

#[test]
fn native_labels_keep_snapshots_for_expressions_the_bridge_cannot_resolve() {
    let mut ctx = TemplateContext::new();
    ctx.set("count", 4);
    for expression in ["1 + 2", "count + 1", "count.upper + '!'", "--2"] {
        let source = format!("button \"Value {{{expression}}}\"");
        let ir = render_template_to_ir(&source, &ctx).unwrap();
        let mut snapshot = ir.clone();
        if let ViewNode::Button { label_parts, .. } = &mut snapshot.root[0] {
            assert!(!label_parts.is_empty());
            label_parts.clear();
        }
        for target in [NativeCodegenTarget::SwiftUi, NativeCodegenTarget::Compose] {
            assert_eq!(
                generate_native_source(&ir, target, "Labels"),
                generate_native_source(&snapshot, target, "Labels"),
                "{target:?}: {expression}"
            );
        }
    }
}
