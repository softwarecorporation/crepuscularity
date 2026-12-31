//! What a phone shell needs from the template that the iPhone and Android companions
//! share: a section's header, the content of a button, the look of a list, colours
//! that follow a dark appearance, and stacks that name their own axis.

use crepuscularity_core::TemplateContext;
use crepuscularity_native::{
    apply_mutations, diff_ir, render_template_to_ir, IrMutation, ViewIr, IR_VERSION,
};
use serde_json::{json, Value};

/// Lowers a template with an empty context and returns its JSON, as a shell reads it.
fn lower(source: &str) -> Value {
    let ir = render_template_to_ir(source, &TemplateContext::new()).expect("lower the template");
    serde_json::to_value(ir).expect("serialize the IR")
}

const COMPANION_SCREEN: &str = "list inset
  section
    span text-xl font-semibold
      \"{title}\"
    span text-zinc-600
      \"{subtitle}\"
    span text-xs text-zinc-600
      \"{linkStatus}\"
    span text-xs font-semibold text-zinc-600
      \"{itemsTitle}\"
    for item in {items}
      button @click=\"choose:{item.id}\"
        hstack gap-3
          span font-medium text-zinc-900
            \"{item.label}\"
          spacer
          span text-sm text-zinc-600
            \"{item.tag}\"
  section header=\"Sent to Rover\"
    for entry in {log}
      vstack gap-2
        span text-xs text-zinc-600
          \"{entry.caption}\"
        span text-sm
          \"{entry.json}\"
";

#[test]
fn companion_screen_keeps_its_header_row_tags_and_inset() {
    let ir = lower(COMPANION_SCREEN);
    assert_eq!(ir["version"], IR_VERSION);
    let list = &ir["root"][0];
    assert_eq!(list["kind"], "list");
    assert_eq!(list["style"]["listStyle"], "inset", "{list}");

    let [items_section, log_section] = [&list["children"][0], &list["children"][1]];
    let row = &items_section["children"][4]["itemBody"][0]["children"][0];
    assert_eq!(row["axis"], "row", "{row}");
    assert_eq!(row["children"][1]["kind"], "spacer", "{row}");
    assert_eq!(row["children"][2]["bind"], "item.tag", "{row}");

    assert_eq!(log_section["header"], "Sent to Rover", "{log_section}");
    assert_eq!(log_section["children"][0]["kind"], "forEach");
}

#[test]
fn section_headers_are_kept_as_text_or_bindings() {
    let ir = lower(concat!(
        "list\n",
        "  section header=\"Sent to Rover\"\n",
        "    span \"a\"\n",
        "  section header={title}\n",
        "    span \"b\"\n",
        "  div header=\"Not a section\"\n",
        "    span \"c\"\n"
    ));
    let literal = &ir["root"][0]["children"][0];
    assert_eq!(literal["kind"], "stack");
    assert_eq!(literal["header"], "Sent to Rover", "{literal}");
    assert!(literal.get("headerBind").is_none(), "{literal}");

    let bound = &ir["root"][0]["children"][1];
    assert_eq!(bound["headerBind"], "title", "{bound}");
    assert!(bound.get("header").is_none(), "{bound}");

    assert!(ir["root"][0]["children"][2].get("header").is_none(), "{ir}");

    let html = lower("<section header=\"Sent to Rover\"><span>a</span></section>");
    assert_eq!(html["root"][0]["header"], "Sent to Rover", "{html}");
}

#[test]
fn bare_hidden_hides_a_section_but_a_false_expression_does_not() {
    let ir = lower("section hidden\n  span \"a\"\nsection hidden={false}\n  span \"b\"");
    assert_eq!(ir["root"][0]["style"]["hidden"], true);
    assert_ne!(ir["root"][1]["style"]["hidden"], true);
}

#[test]
fn button_children_with_layout_become_button_content() {
    let ir = lower(concat!(
        "for item in {items}\n",
        "  button @click=\"choose:{item.id}\"\n",
        "    hstack gap-3\n",
        "      span font-medium text-zinc-900 \"{item.label}\"\n",
        "      spacer\n",
        "      span text-sm text-zinc-600 \"{item.tag}\"\n"
    ));
    let button = &ir["root"][0]["itemBody"][0];
    assert_eq!(button["kind"], "button");
    assert_eq!(button["onClick"], "choose:{item.id}");
    // The label stays for a shell that reads no content.
    assert_eq!(
        button["labelParts"],
        json!([{"kind": "expr", "value": "item.label"}])
    );

    let row = &button["children"][0];
    assert_eq!(row["kind"], "stack", "{button}");
    assert_eq!(row["axis"], "row");
    assert_eq!(row["spacing"], 12.0);
    assert_eq!(row["children"][0]["bind"], "item.label");
    assert_eq!(row["children"][0]["style"]["fontWeight"], 500);
    assert_eq!(row["children"][1]["kind"], "spacer");
    assert_eq!(row["children"][2]["bind"], "item.tag");
    assert_eq!(row["children"][2]["style"]["fontSize"], 14.0);
}

#[test]
fn text_only_button_children_stay_in_the_label() {
    let ir = lower("button @click=\"send\"\n  \"Send {name}\"");
    assert_eq!(ir["root"][0]["onClick"], "send");
    assert_eq!(
        ir["root"][0]["labelParts"],
        json!([{"kind": "literal", "value": "Send "}, {"kind": "expr", "value": "name"}])
    );
    assert!(ir["root"][0].get("children").is_none(), "{ir}");
}

#[test]
fn control_flow_inside_a_button_is_content() {
    let ir = lower(concat!(
        "button @click=\"pick\"\n",
        "  for option in {options}\n",
        "    if {option.visible}\n",
        "      span \"{option}\""
    ));
    let [each, ..] = &ir["root"][0]["children"]
        .as_array()
        .expect("button content")[..]
    else {
        panic!("{ir}");
    };
    assert_eq!(each["kind"], "forEach");
    assert_eq!(each["itemBody"][0]["kind"], "if");
    assert_eq!(each["itemBody"][0]["thenChildren"][0]["bind"], "option");

    // A web view is content too, where it used to be dropped from a button's label.
    let html =
        lower("<button><island src='https://example.invalid/view' adapter='webview'/></button>");
    assert_eq!(html["root"][0]["children"][0]["kind"], "webView", "{html}");
}

#[test]
fn inset_lists_name_their_style() {
    for source in ["list inset\n  span \"Row\"", "ul inset\n  li \"Row\""] {
        let ir = lower(source);
        assert_eq!(ir["root"][0]["kind"], "list");
        assert_eq!(
            ir["root"][0]["style"]["listStyle"], "inset",
            "{source}: {ir}"
        );
    }
    let plain = lower("list\n  span \"Row\"");
    assert!(plain["root"][0].get("style").is_none(), "{plain}");

    // `inset` on an element that is not a list stays a class only.
    let div = lower("div inset\n  span \"Row\"");
    assert!(div["root"][0]["style"].get("listStyle").is_none(), "{div}");
}

#[test]
fn dark_variants_carry_text_and_background_colours() {
    let ir = lower(concat!(
        "div bg-white dark:bg-zinc-900 dark:p-4\n",
        "  span text-zinc-600 dark:text-zinc-400 \"Theme\""
    ));
    let background = &ir["root"][0]["style"];
    assert_eq!(background["backgroundColor"], "#ffffff");
    assert_eq!(background["backgroundColorDark"], "#18181b", "{background}");
    // Variants with no slot in the IR stay ignored.
    assert!(background.get("padding").is_none(), "{background}");

    let text = &ir["root"][0]["children"][0]["style"];
    assert_eq!(text["foregroundColor"], "#52525c");
    assert_eq!(text["foregroundColorDark"], "#9f9fa9", "{text}");
}

#[test]
fn hstack_and_vstack_name_their_axis() {
    let ir = lower("hstack gap-3\n  span \"a\"\nvstack gap-2\n  span \"b\"\ndiv\n  span \"c\"\ndiv flex-row\n  span \"d\"");
    let axes: Vec<&str> = ir["root"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| node["axis"].as_str().unwrap())
        .collect();
    assert_eq!(axes, ["row", "column", "column", "row"]);
}

#[test]
fn a_changed_header_or_button_content_replaces_its_node() {
    let lower = |first_header: &str, tag: &str| {
        render_template_to_ir(
            &format!(
                "section header=\"{first_header}\"\n  button @click=\"a\"\n    span \"a\"\nsection header=\"Kept\"\n  button @click=\"b\"\n    span \"{tag}\""
            ),
            &TemplateContext::new(),
        )
        .unwrap()
    };
    let first = lower("One", "b");
    let second = lower("Two", "c");
    assert_eq!(second.version, IR_VERSION);
    let changes = diff_ir(&first, &second);
    let paths: Vec<&Vec<usize>> = changes
        .iter()
        .map(|change| match change {
            IrMutation::ReplaceNode { path, .. } => path,
            other => panic!("{other:?}"),
        })
        .collect();
    // The section with the new header is replaced whole, down to its unchanged button.
    assert_eq!(paths, [&vec![0], &vec![1, 0]]);

    let mut patched: ViewIr = first.clone();
    apply_mutations(&mut patched, &changes).expect("apply the patch");
    assert_eq!(patched, second);

    assert!(diff_ir(&second, &second).is_empty());
}
