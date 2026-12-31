//! One template for each View IR node kind, generated for SwiftUI and for Jetpack
//! Compose. Each test states what both phones make of the same template.

use crepuscularity_core::TemplateContext;
use crepuscularity_native::{generate_native_source, render_template_to_ir, NativeCodegenTarget};

fn generated(source: &str, target: NativeCodegenTarget) -> String {
    let ir = render_template_to_ir(source, &TemplateContext::new()).expect("lower the template");
    generate_native_source(&ir, target, "Screen")
}

/// Both generators hold every expected line of their column.
fn on_both(source: &str, swiftui: &[&str], compose: &[&str]) {
    let swift = generated(source, NativeCodegenTarget::SwiftUi);
    let kotlin = generated(source, NativeCodegenTarget::Compose);
    for line in swiftui {
        assert!(swift.contains(line), "SwiftUI lacks {line:?}:\n{swift}");
    }
    for line in compose {
        assert!(kotlin.contains(line), "Compose lacks {line:?}:\n{kotlin}");
    }
}

#[test]
fn text_reads_its_content_and_follows_the_appearance() {
    on_both(
        "div\n  span text-sm font-semibold text-zinc-600 dark:text-zinc-400 \"{name}\"",
        &[
            "Text(CrepusActions.model.text(\"name\"))",
            ".font(.system(size: 14.0))",
            ".fontWeight(.semibold)",
            ".foregroundStyle(crepusColor(Color(red: 0.322, green: 0.322, blue: 0.361, opacity: 1.000), Color(red: 0.624, green: 0.624, blue: 0.663, opacity: 1.000)))",
        ],
        &[
            "Text(CrepusStateStore.text(\"name\"), fontSize = 14.0.sp, fontWeight = FontWeight.SemiBold, color = crepusColor(0xFF52525C, 0xFF9F9FA9))",
            "private fun crepusColor(light: Long, dark: Long = light): Color",
            "import androidx.compose.foundation.isSystemInDarkTheme",
        ],
    );
}

#[test]
fn a_colour_without_a_dark_variant_stays_fixed() {
    on_both(
        "div bg-red-500\n  span text-blue-500 \"Fixed\"",
        &[".background(Color(red: 0.984, green: 0.173, blue: 0.212, opacity: 1.000))"],
        &[".background(Color(0xFFFB2C36))"],
    );
    assert!(
        !generated("span text-blue-500 \"Fixed\"", NativeCodegenTarget::Compose)
            .contains("crepusColor(")
    );
}

#[test]
fn an_if_reads_its_condition_from_the_model() {
    on_both(
        "if {open}\n  span \"Open\"\nelse\n  span \"Shut\"",
        &["if CrepusActions.model.bool(\"open\") {", "} else {"],
        &["if (CrepusStateStore.bool(\"open\")) {", "} else {"],
    );
}

#[test]
fn a_for_each_loops_over_a_model_list() {
    on_both(
        "for item in {items}\n  span \"{item.label}\"",
        &[
            "ForEach(Array(CrepusActions.model.items(\"items\").enumerated()), id: \\.offset)",
            "CrepusActions.model.text(\"item.label\", scopeName: \"item\"",
        ],
        &[
            "CrepusStateStore.items(\"items\").forEachIndexed",
            "CrepusStateStore.text(\"item.label\", scopeName = \"item\"",
        ],
    );
}

#[test]
fn a_row_and_a_column_keep_their_gap_alignment_and_a_spacer_that_gives_way() {
    on_both(
        "hstack gap-3 items-center\n  span \"Label\"\n  spacer\n  span \"Tag\"",
        &[
            "HStack(alignment: .center, spacing: 12.0)",
            "Spacer()",
        ],
        &[
            "horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically",
            "Spacer(modifier = Modifier.weight(1f))",
        ],
    );
    on_both(
        "vstack gap-2 p-3 rounded-xl bg-white dark:bg-zinc-900\n  span \"Card\"",
        &[
            "VStack(alignment: .leading, spacing: 8.0)",
            ".padding(12)",
            ".background(crepusColor(Color(red: 1.000, green: 1.000, blue: 1.000, opacity: 1.000), Color(red: 0.094, green: 0.094, blue: 0.106, opacity: 1.000)))",
            "func crepusColor(_ light: Color, _ dark: Color) -> Color",
            ".clipShape(RoundedRectangle(cornerRadius: 12.0))",
        ],
        &[
            ".clip(RoundedCornerShape(12.dp)).background(crepusColor(0xFFFFFFFF, 0xFF18181B))",
            ".padding(12.dp)",
            "verticalArrangement = Arrangement.spacedBy(8.dp)",
        ],
    );
}

#[test]
fn a_section_shows_its_header_as_a_title() {
    on_both(
        "section header=\"Sent to Rover\"\n  span \"Row\"",
        &[
            "Text(\"Sent to Rover\")",
            ".font(.subheadline).foregroundStyle(.secondary)",
        ],
        &[
            "Text(\"Sent to Rover\", fontSize = 14.0.sp, fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.onSurfaceVariant)",
        ],
    );
    on_both(
        "section header={title}\n  span \"Row\"",
        &["Text(CrepusActions.model.text(\"title\"))"],
        &["Text(CrepusStateStore.text(\"title\"), fontSize = 14.0.sp"],
    );
}

#[test]
fn forwarded_headers_and_button_text_keep_their_row_when_an_include_shadows_it() {
    let files = std::collections::HashMap::from([
        (
            "main.crepus".into(),
            concat!(
                "$: let account = row\n",
                "for row in rows\n",
                "  include card.crepus outer={row} owner={account}\n",
                "    section header={row.description}",
            )
            .into(),
        ),
        (
            "card.crepus".into(),
            concat!(
                "for row in others\n",
                "  list inset\n",
                "    section header={outer.title}\n",
                "    section header={row.subtitle}\n",
                "    section header={owner.name}\n",
                "  button @click=\"choose\"\n",
                "    {outer.label}\n",
                "    {row.tag}\n",
                "    {owner.caption}\n",
                "    span font-bold \"{outer.detail}\"\n",
                "    span \"Choose\"\n",
                "  slot",
            )
            .into(),
        ),
    ]);
    let mut ctx = TemplateContext::new();
    ctx.set("row", "Document");
    let ir = crepuscularity_native::render_from_files(&files, "main.crepus", &ctx).unwrap();
    let ir = serde_json::from_str(&serde_json::to_string(&ir).unwrap()).unwrap();
    for (target, sep) in [
        (NativeCodegenTarget::SwiftUi, ": "),
        (NativeCodegenTarget::Compose, " = "),
    ] {
        let source = generate_native_source(&ir, target, "Screen");
        for (field, suffix) in [
            ("title", ""),
            ("description", ""),
            ("subtitle", "__depth1"),
            ("label", ""),
            ("detail", ""),
            ("tag", "__depth1"),
        ] {
            let read = format!("text(\"row.{field}\", scopeName{sep}\"row\", scope{sep}`__crepusItem_726f77{suffix}`)");
            assert!(source.contains(&read), "{target:?} lacks {read}:\n{source}");
        }
        assert!(
            source.contains("text(\"row.caption\")"),
            "{target:?}:\n{source}"
        );
        assert!(
            source.contains("text(\"row.name\")"),
            "{target:?}:\n{source}"
        );
    }
}

#[test]
fn actions_keep_each_placeholder_in_its_author_scope() {
    let files = std::collections::HashMap::from([
        (
            "main.crepus".into(),
            concat!(
                "$: let account = row\n",
                "for row in rows\n",
                "  include card.crepus outer={row} owner={account}\n",
                "    button @click=\"slot:{row.slotId}\" @longpress=\"hold:{row.holdId}\" \"Slot\"\n",
                "    toggle @change=\"change:{row.toggleId}\" \"Ready\"",
            )
            .into(),
        ),
        (
            "card.crepus".into(),
            concat!(
                "$: let tag = 'pinned'\n",
                "for row in others\n",
                "  button @click=\"choose:{outer.id}:{row.id}:{owner.id}:{tag}\" \"Choose\"\n",
                "  div @longpress=\"inspect:{outer.inspectId}\"\n",
                "    slot",
            )
            .into(),
        ),
    ]);
    let ir =
        crepuscularity_native::render_from_files(&files, "main.crepus", &TemplateContext::new())
            .unwrap();
    let ir = serde_json::from_str(&serde_json::to_string(&ir).unwrap()).unwrap();
    for (target, store, sep) in [
        (NativeCodegenTarget::SwiftUi, "CrepusActions.model", ": "),
        (NativeCodegenTarget::Compose, "CrepusStateStore", " = "),
    ] {
        let source = generate_native_source(&ir, target, "Screen");
        let read = |field: &str, suffix: &str| {
            format!("{store}.text(\"row.{field}\", scopeName{sep}\"row\", scope{sep}`__crepusItem_726f77{suffix}`)")
        };
        let choose = format!(
            "\"choose:\" + {} + \":\" + {} + \":\" + {store}.text(\"row.id\") + \":\" + \"pinned\"",
            read("id", ""),
            read("id", "__depth1")
        );
        assert!(
            source.contains(&choose),
            "{target:?} lacks {choose}:\n{source}"
        );
        for (action, field) in [
            ("slot", "slotId"),
            ("hold", "holdId"),
            ("inspect", "inspectId"),
            ("change", "toggleId"),
        ] {
            let expected = format!("\"{action}:\" + {}", read(field, ""));
            assert!(
                source.contains(&expected),
                "{target:?} lacks {expected}:\n{source}"
            );
        }
    }
}

#[test]
fn a_button_of_plain_text_is_a_text_button() {
    on_both(
        "div\n  button @click=\"go\"\n    \"Go\"",
        &[
            "Button(action: { CrepusActions.perform(\"go\") }) {",
            "Text(\"Go\")",
        ],
        &[
            "TextButton(onClick = { CrepusActions.perform(\"go\") })",
            "Text(\"Go\")",
        ],
    );
}

#[test]
fn a_button_with_a_background_is_a_filled_button() {
    on_both(
        "div\n  button bg-zinc-900 text-white @click=\"go\"\n    \"Go\"",
        &[".background(Color(red: 0.094, green: 0.094, blue: 0.106, opacity: 1.000))"],
        &[
            "Button(onClick = { CrepusActions.perform(\"go\") }",
            "containerColor = Color(0xFF18181B)",
        ],
    );
}

#[test]
fn a_button_shows_its_content_and_a_tap_names_the_item() {
    on_both(
        concat!(
            "for item in {items}\n",
            "  button @click=\"choose:{item.id}\"\n",
            "    hstack gap-3\n",
            "      span \"{item.label}\"\n",
            "      spacer\n",
            "      span \"{item.tag}\""
        ),
        &[
            "CrepusActions.perform(\"choose:\" + CrepusActions.model.text(\"item.id\", scopeName: \"item\"",
            "HStack(alignment: .top, spacing: 12.0)",
            "Text(CrepusActions.model.text(\"item.tag\", scopeName: \"item\"",
        ],
        &[
            "CrepusActions.perform(\"choose:\" + CrepusStateStore.text(\"item.id\", scopeName = \"item\"",
            "Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)",
            "CrepusStateStore.text(\"item.tag\", scopeName = \"item\"",
        ],
    );
    on_both(
        "for row in rows\n  button @click=\"choose\"\n    {row.name}\n    span \"Tag\"",
        &[
            "Text(CrepusActions.model.text(\"row.name\", scopeName: \"row\"",
            "Text(\"Tag\")",
        ],
        &[
            "Text(CrepusStateStore.text(\"row.name\", scopeName = \"row\"",
            "Text(\"Tag\")",
        ],
    );
}

#[test]
fn web_buttons_keep_computed_text_live_through_aliases() {
    let mut ctx = TemplateContext::new();
    ctx.set("name", "Ada");
    let ir = render_template_to_ir(
        "$: let count = name.trim.length\nbutton\n  span \"{name.upper}\"\n  {count}",
        &ctx,
    )
    .unwrap();
    let ir = serde_json::from_str(&serde_json::to_string(&ir).unwrap()).unwrap();
    for (source, scope) in [
        (crepuscularity_native::emit_svelte_component(&ir), "scope"),
        (
            crepuscularity_native::emit_solid_component(&ir, "Screen"),
            "scope()",
        ),
    ] {
        for expected in [
            format!(r#"__crepusText(__crepusProperty({scope}.name, "upper"))"#),
            format!(
                r#"__crepusText(__crepusProperty(__crepusProperty({scope}.name, "trim"), "length"))"#
            ),
        ] {
            assert!(source.contains(&expected), "missing {expected}:\n{source}");
        }
    }
}

#[test]
fn compound_button_text_uses_the_native_snapshot_and_live_web_expression() {
    let mut ctx = TemplateContext::new();
    ctx.set("name", "Ada");
    let ir = render_template_to_ir("button\n  span \"{name + '!'}\"", &ctx).unwrap();
    let ir = serde_json::from_str(&serde_json::to_string(&ir).unwrap()).unwrap();
    for target in [NativeCodegenTarget::SwiftUi, NativeCodegenTarget::Compose] {
        let source = generate_native_source(&ir, target, "Screen");
        assert!(source.contains("Text(\"Ada!\""), "{target:?}:\n{source}");
    }
    let web = crepuscularity_native::emit_svelte_component(&ir);
    assert!(web.contains("__crepusText(scope.name + '!')"), "{web}");
}

#[test]
fn compound_button_text_keeps_local_values_and_forwards_live_roots() {
    let files = std::collections::HashMap::from([
        (
            "main.crepus".into(),
            "include card.crepus name=\"Ada\" person={user}".into(),
        ),
        (
            "card.crepus".into(),
            concat!(
                "button\n",
                "  span \"Tag\"\n",
                "  {name + '!'}\n",
                "  span \"{person.name + ' name'}\"\n",
                "  {person.name + name}",
            )
            .into(),
        ),
    ]);
    let mut ctx = TemplateContext::new();
    ctx.set("name", "Root");
    let mut user = TemplateContext::new();
    user.set("name", "Grace");
    ctx.set("user", crepuscularity_core::TemplateValue::Scope(user));
    let ir = crepuscularity_native::render_from_files(&files, "main.crepus", &ctx).unwrap();
    let web = crepuscularity_native::emit_svelte_component(&ir);
    assert!(web.contains("Ada!") && web.contains("GraceAda"), "{web}");
    assert!(
        web.contains("__crepusText(scope.user?.name + ' name')"),
        "{web}"
    );
    assert!(
        !web.contains("scope.name +") && !web.contains("scope.person"),
        "{web}"
    );
}

#[test]
fn compound_button_text_uses_the_loop_that_provided_the_prop() {
    let files = std::collections::HashMap::from([
        (
            "main.crepus".into(),
            "for row in rows\n  include card.crepus outer={row} owner={user}".into(),
        ),
        (
            "card.crepus".into(),
            "for row in other\n  button\n    span \"Tag\"\n    {outer.title + owner.name}\n    {row.title + '!'}".into(),
        ),
    ]);
    let ir =
        crepuscularity_native::render_from_files(&files, "main.crepus", &TemplateContext::new())
            .unwrap();
    let web = crepuscularity_native::emit_svelte_component(&ir);
    assert!(
        web.contains("__crepusText(_crepusItem0?.title + scope.user?.name)"),
        "{web}"
    );
    assert!(
        web.contains("__crepusText(_crepusItem1?.title + '!')"),
        "{web}"
    );
}

#[test]
fn structured_buttons_snapshot_computed_text_but_keep_object_fields_live() {
    let mut ctx = TemplateContext::new();
    ctx.set("name", "Ada");
    let mut user = TemplateContext::new();
    user.set("upper", "Live field");
    ctx.set("user", crepuscularity_core::TemplateValue::Scope(user));
    let ir = render_template_to_ir(
        concat!(
            "$: let count = name.trim.length\n",
            "button @click=\"choose\"\n",
            "  {name.upper}\n",
            "  span \"{count}\"\n",
            "  {user.upper}\n",
            "  span \"Tag\"",
        ),
        &ctx,
    )
    .unwrap();
    for target in [NativeCodegenTarget::SwiftUi, NativeCodegenTarget::Compose] {
        let source = generate_native_source(&ir, target, "Screen");
        for text in [
            "Text(\"ADA\"",
            "Text(\"3\"",
            "text(\"user.upper\")",
            "Text(\"Tag\"",
        ] {
            assert!(source.contains(text), "{target:?} lacks {text}:\n{source}");
        }
    }
}

#[test]
fn a_toggle_and_a_checkbox_switch_a_model_value() {
    for (tag, bind) in [("toggle", "photos"), ("checkbox", "clipboard")] {
        let source = format!("{tag} bind={bind} @change=\"sync\"\n  \"{bind}\"");
        on_both(
            &source,
            &[
                &format!("Binding(get: {{ CrepusActions.model.bool(\"{bind}\") }}"),
                "CrepusActions.performChange(\"sync\"",
            ],
            &[
                &format!("Switch(checked = CrepusStateStore.draftBool(\"{bind}\")"),
                "CrepusActions.performChange(\"sync\"",
            ],
        );
    }
}

#[test]
fn a_slider_moves_a_model_number() {
    on_both(
        "slider bind=quota value=25 min=0 max=100 step=5 label=\"Quota\"",
        &[
            "Text(\"Quota\")",
            "Slider(value: Binding(get: { Swift.min(Swift.max(CrepusActions.model.number(\"quota\")",
        ],
        &[
            "Text(\"Quota\")",
            "Slider(value = CrepusStateStore.draftNumber(\"quota\")",
        ],
    );
}

#[test]
fn progress_and_meter_show_a_fraction() {
    on_both(
        "progress value=62 max=100 label=\"Transfer\"",
        &["ProgressView(\"Transfer\", value: 62.0, total: 100.0)"],
        &[
            "Text(\"Transfer\")",
            "LinearProgressIndicator(progress = 62.0f / 100.0f)",
        ],
    );
    on_both(
        "meter value=512 min=0 max=1024 label=\"Storage\"",
        &["ProgressView(\"Storage\", value: 0.5, total: 1.0)"],
        &["LinearProgressIndicator(progress = 0.5f / 1.0f)"],
    );
}

#[test]
fn a_badge_is_a_line_of_text_on_both() {
    on_both(
        "div\n  badge tone=\"success\"\n    \"Online\"",
        &["Text(\"Online\")"],
        &["Text(\"Online\")"],
    );
}

#[test]
fn a_divider_draws_a_rule_and_a_spacer_keeps_its_size() {
    on_both(
        "div\n  divider",
        &["VStack(spacing: 0) { Divider() }"],
        &["HorizontalDivider()"],
    );
    on_both(
        "div\n  spacer size=16",
        &["Spacer(minLength: 16.0)"],
        &["Spacer(modifier = Modifier.height(16.0.dp))"],
    );
}

#[test]
fn an_image_shows_its_altitude_text_until_pixels_are_loaded() {
    on_both(
        "div\n  img object-cover object-center src=\"https://example.com/acme.png\" alt=\"Acme preview\"",
        &["Text(\"Acme preview\")"],
        &["Text(\"Acme preview\")"],
    );
}

#[test]
fn a_link_opens_its_address() {
    on_both(
        "a href=\"https://example.com\"\n  span \"Site\"",
        &["SwiftUI.Link(destination:"],
        &["__crepusUriHandler.openUri(\"https://example.com\")"],
    );
}

#[test]
fn a_web_view_loads_its_page() {
    on_both(
        "iframe src=\"https://example.com\"",
        &["CrepusWebView(source: \"https://example.com\")"],
        &["AndroidView("],
    );
}

#[test]
fn a_scroll_views_along_its_axis() {
    for source in [
        "div\n  div flex overflow-x-auto gap-2\n    span \"A\"",
        "div\n  scroll axis=\"row\"\n    span \"A\"",
    ] {
        on_both(
            source,
            &["ScrollView(.horizontal)"],
            &["Row(modifier = Modifier.horizontalScroll(rememberScrollState())"],
        );
    }
    on_both(
        "div\n  scrollview axis=\"column\"\n    span \"A\"",
        &["ScrollView(.vertical)"],
        &["Column(modifier = Modifier.verticalScroll(rememberScrollState())"],
    );
}

#[test]
fn a_list_is_a_list_and_an_inset_list_groups_rows_under_headers() {
    on_both("list\n  span \"Row\"", &["List {"], &["LazyColumn("]);
    on_both(
        "list inset\n  section header=\"Sent to Rover\"\n    span \"First\"\n    span \"Second\"",
        &[
            ".listStyle(.inset)",
            "Section {\n                Text(\"First\")",
            "} header: {\n                Text(\"Sent to Rover\")",
        ],
        &[
            ".padding(horizontal = 16.dp)",
            "Text(\"Sent to Rover\", fontSize = 12.0.sp",
            "Column(modifier = Modifier.clip(RoundedCornerShape(12.dp)).background(MaterialTheme.colorScheme.surfaceColorAtElevation(3.dp)))",
            "HorizontalDivider(",
        ],
    );
    on_both(
        "ul\n  li\n    span \"Row\"",
        &["VStack(alignment: .leading, spacing: 4.0)"],
        &["LazyColumn(", "Text(\"Row\")"],
    );
}

#[test]
fn an_input_edits_a_model_text() {
    on_both(
        "input bind=note placeholder=\"Search\" @change=\"save\"",
        &[
            "TextField(\"Search\", text: Binding(get: { CrepusActions.model.text(\"note\") }",
            "CrepusActions.performChange(\"save\", bind: \"note\"",
        ],
        &[
            "onValueChange = { CrepusActions.performChange(\"save\", \"note\", JsonPrimitive(it)) }",
            "placeholder = { Text(\"Search\") }",
        ],
    );
}

#[test]
fn a_picker_chooses_one_option() {
    on_both(
        "picker bind=mode\n  span value=\"home\" \"Home\"\n  span value=\"away\" \"Away\"",
        &[
            "Picker(\"\", selection: Binding(get: { CrepusActions.model.text(\"mode\") }",
            "Text(\"Home\").tag(\"home\")",
        ],
        &["FilterChip(selected =", "label = { Text(\"Home\") })"],
    );
}

#[test]
fn tabs_switch_between_panels() {
    on_both(
        concat!(
            "tabs bind=tab\n",
            "  tab value=\"one\" label=\"One\"\n",
            "    span \"First\"\n",
            "  tab value=\"two\" label=\"Two\"\n",
            "    span \"Second\""
        ),
        &[
            "TabView(selection: Binding(get: { CrepusActions.model.text(\"tab\") }",
            ".tabItem { Text(\"One\") }",
            "Text(\"Second\")",
        ],
        &[
            "NavigationBar {",
            "NavigationBarItem(selected =",
            "Text(\"Second\")",
        ],
    );
}

#[test]
fn a_dropzone_is_a_frame_and_a_file_picker_a_button() {
    on_both(
        "dropzone @drop=\"import\" accept=\"image/*\" border rounded p-4\n  span \"Drop files\"",
        &["Text(\"Drop files\")", ".border(Color.gray, width: 1.0)"],
        &["Text(\"Drop files\")", ".border(1.dp,"],
    );
    on_both(
        "div\n  file-picker accept=\"image/*\" @pick=\"pick\"\n    \"Choose media\"",
        &["Button(action: { CrepusActions.perform(\"pick\") })"],
        &["Button(onClick = { CrepusActions.perform(\"pick\") })"],
    );
}

#[test]
fn a_slot_rotate_shows_its_first_phrase() {
    on_both(
        "div\n  slot-rotate interval={3200}\n    \"One\"\n    \"Two\"",
        &["Text(\"One\")"],
        &["Text(\"One\")"],
    );
}

#[test]
fn the_companion_screen_is_the_same_list_of_groups_on_both() {
    let source = include_str!("../../../examples/native-shells/views/companion-screen.crepus");
    on_both(
        source,
        &[
            "Section {",
            "} header: {\n                Text(CrepusActions.model.text(\"itemsTitle\"))",
            "} header: {\n                Text(\"Sent to Rover\")",
            ".listStyle(.inset)",
            "crepusColor(",
        ],
        &[
            "Text(CrepusStateStore.text(\"itemsTitle\"), fontSize = 12.0.sp",
            "Text(\"Sent to Rover\", fontSize = 12.0.sp",
            ".padding(horizontal = 16.dp)",
            "crepusColor(",
        ],
    );
}
