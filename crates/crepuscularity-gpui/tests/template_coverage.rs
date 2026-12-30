//! Downstream macro/type fixtures. They construct elements without opening a window.
//! Native dispatch, image layout and accessibility acceptance need headless/UI tests.
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

use crepuscularity_gpui::view;
use gpui::{prelude::*, App, IntoElement, RenderOnce, Window};

#[derive(gpui::IntoElement)]
struct MyCard;

impl MyCard {
    fn new() -> Self {
        Self
    }

    fn id(self, _id: &str) -> Self {
        self
    }
}

impl RenderOnce for MyCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        gpui::div().child("Card")
    }
}

#[test]
fn custom_loop_roots_do_not_require_an_interactive_builder() {
    let items = [1, 2];
    let _ = view!(
        r#"
div
    for item in {items.iter()}
        MyCard key={item} bind:id={"custom-id"}
"#
    )
    .into_any_element();
}

#[test]
fn keyed_loop_ids_follow_the_row_and_its_descendants_across_reorders() {
    fn ids(items: [(&str, &str); 2]) -> Vec<gpui::ElementId> {
        let mut ids = Vec::new();
        let mut evaluations = 0;
        let _ = view!(
            r#"
div
    for item in {items.iter()}
        div key={{ evaluations += 1; item.0 }} bind:native={|el| { ids.push(gpui::Element::id(&el).unwrap()); el }}
            for child in {std::iter::once(item.1)}
                button key={child} bind:native={|el| { ids.push(gpui::Element::id(&el).unwrap()); el }}
"#
        );
        assert_eq!(evaluations, 2);
        ids
    }
    let first = ("a:b", "c");
    let second = ("a", "b:c");
    let before = ids([first, second]);
    let after = ids([second, first]);
    assert_eq!(before.len(), 4);
    assert_ne!(before[0], before[2]);
    assert_ne!(before[1], before[3]);
    assert_eq!(&before[..2], &after[2..]);
    assert_eq!(&before[2..], &after[..2]);
    let repeated_child = ids([("first", "save"), ("second", "save")]);
    assert_ne!(repeated_child[0], repeated_child[2]);
}

#[test]
fn native_tuple_ids_remain_typed_inside_loops() {
    let items = [1usize, 2];
    let mut ids = Vec::new();
    let _ = view!(
        r#"
div
    for item in {items.iter()}
        button bind:id={("row", *item)} bind:native={|el| { ids.push(gpui::Element::id(&el).unwrap()); el }}
            "Save"
"#
    )
    .into_any_element();
    assert_eq!(ids, items.map(|item| gpui::ElementId::from(("row", item))));
}

#[gpui::test]
fn filtered_inline_handlers_can_retain_non_copy_captures(cx: &mut gpui::TestAppContext) {
    let counter = Arc::new(AtomicUsize::new(0));
    cx.update(|app| {
        // Filtered listeners retain an entity context, matching the production macro contract.
        let _entity = app.new(|cx: &mut gpui::Context<()>| {
            let _ = view!(r#"
div @keydown|ctrl+s={move |event, _window, _cx| { if event.keystroke.key == "s" { counter.fetch_add(1, Ordering::Relaxed); } }}
"#).into_any_element();
        });
    });
}

#[test]
fn images_state_styles_and_native_builders_expand_against_ce() {
    let selected = true;
    let _ = view!(
        r#"
div hover:bg-red-500 hover:text-white class:hover:p-4={selected}
    img src={"logo.png"} alt={"Logo"} w-6 h-6
    svg src={"icon.svg"} w-6 h-6
    button disabled bind:native={|el| el.occlude()}
        "Disabled"
"#
    )
    .into_any_element();
}

#[test]
fn native_bindings_transform_the_completed_builder_once() {
    let mut calls = Vec::new();
    let mut button = view!(
        r#"
button bind:disabled={true} bind:native={|el| { calls.push("button"); el.opacity(0.75) }}
    div bind:native={|el| { calls.push("child"); el }}
"#
    );
    assert_eq!(calls, ["child", "button"]);
    assert_eq!(button.style().opacity, Some(0.75));
}

#[test]
fn original_gpui_namespace_preserves_shadowed_types() {
    // These paths deliberately bypass Crepuscularity's compatibility Anchor.
    let _: Option<crepuscularity_gpui::gpui::Anchor> = None;
    let _: Option<crepuscularity_gpui::gpui::WindowButton> = None;
}
