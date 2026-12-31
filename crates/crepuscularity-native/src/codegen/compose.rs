use crate::ir::{StackAxis, ViewIr, ViewNode, ViewStyle};

use super::shared::{
    bool_literal, finite_opt, indent_str, nonnegative_opt, text_line_limit,
    vertical_divider_height, ScopeBinding, KOTLIN,
};

pub(super) fn generate_compose(ir: &ViewIr, view_name: &str) -> String {
    let mut body = compose_nodes(&ir.root, 1, &[]);
    let link_imports = if body.contains("__crepusUriHandler.openUri(") {
        body = format!("    val __crepusUriHandler = LocalUriHandler.current\n{body}");
        "import androidx.compose.foundation.clickable\nimport androidx.compose.ui.platform.LocalUriHandler\n"
    } else {
        ""
    };
    let webview_imports =
        "import android.webkit.WebView\nimport android.webkit.WebViewClient\nimport androidx.compose.ui.viewinterop.AndroidView\n";
    let source = format!(
        "import androidx.compose.foundation.background\nimport androidx.compose.foundation.border\nimport androidx.compose.foundation.horizontalScroll\nimport androidx.compose.foundation.layout.Arrangement\nimport androidx.compose.foundation.layout.Column\nimport androidx.compose.foundation.layout.ExperimentalLayoutApi\nimport androidx.compose.foundation.layout.FlowRow\nimport androidx.compose.foundation.layout.PaddingValues\nimport androidx.compose.foundation.layout.Row\nimport androidx.compose.foundation.layout.Spacer\nimport androidx.compose.foundation.layout.fillMaxHeight\nimport androidx.compose.foundation.layout.fillMaxSize\nimport androidx.compose.foundation.layout.fillMaxWidth\nimport androidx.compose.foundation.layout.height\nimport androidx.compose.foundation.layout.heightIn\nimport androidx.compose.foundation.layout.offset\nimport androidx.compose.foundation.layout.padding\nimport androidx.compose.foundation.layout.width\nimport androidx.compose.foundation.layout.widthIn\nimport androidx.compose.foundation.lazy.LazyColumn\nimport androidx.compose.foundation.rememberScrollState\nimport androidx.compose.foundation.shape.RoundedCornerShape\nimport androidx.compose.foundation.verticalScroll\nimport androidx.compose.material3.Button\nimport androidx.compose.material3.ButtonDefaults\nimport androidx.compose.material3.HorizontalDivider\nimport androidx.compose.material3.VerticalDivider\nimport androidx.compose.material3.FilterChip\nimport androidx.compose.material3.LinearProgressIndicator\nimport androidx.compose.material3.LocalContentColor\nimport androidx.compose.material3.NavigationBar\nimport androidx.compose.material3.NavigationBarItem\nimport androidx.compose.material3.Scaffold\nimport androidx.compose.material3.Slider\nimport androidx.compose.material3.Switch\nimport androidx.compose.material3.Text\nimport androidx.compose.material3.TextField\nimport androidx.compose.runtime.Composable\nimport androidx.compose.runtime.CompositionLocalProvider\nimport androidx.compose.ui.Alignment\nimport androidx.compose.ui.Modifier\nimport androidx.compose.ui.draw.alpha\nimport androidx.compose.ui.draw.clip\nimport androidx.compose.ui.draw.rotate\nimport androidx.compose.ui.draw.scale\nimport androidx.compose.ui.graphics.Color\nimport androidx.compose.ui.text.font.FontFamily\nimport androidx.compose.ui.text.font.FontStyle\nimport androidx.compose.ui.text.font.FontWeight\nimport androidx.compose.ui.text.input.PasswordVisualTransformation\nimport androidx.compose.ui.text.style.TextAlign\nimport androidx.compose.ui.text.style.TextDecoration\nimport androidx.compose.ui.text.style.TextOverflow\nimport androidx.compose.ui.unit.dp\nimport androidx.compose.ui.unit.sp\nimport kotlinx.serialization.json.JsonElement\nimport kotlinx.serialization.json.JsonObject\nimport kotlinx.serialization.json.JsonPrimitive\n\nobject CrepusActions {{\n    private val executor: java.util.concurrent.ExecutorService =\n        java.util.concurrent.Executors.newSingleThreadExecutor {{ task ->\n            Thread(task, \"crepus-actions\").apply {{ isDaemon = true }}\n        }}\n    var dispatch: (String) -> String = {{ \"{{}}\" }}\n    var resultSink: (String) -> Unit = {{}}\n\n    fun applyResult(raw: String) {{\n        CrepusStateStore.applyResult(raw)\n    }}\n\n    fun perform(action: String) {{\n        val dispatch = dispatch\n        val resultSink = resultSink\n        executor.execute {{\n            val result = try {{\n                dispatch(action)\n            }} catch (error: Exception) {{\n                CrepusRustActions.queuedChangeError(error)\n            }}\n            val delivered = java.util.concurrent.CountDownLatch(1)\n            check(android.os.Handler(android.os.Looper.getMainLooper()).post {{\n                try {{\n                    resultSink(result)\n                }} finally {{\n                    delivered.countDown()\n                }}\n            }}) {{ \"main looper unavailable\" }}\n            awaitDelivery(delivered)\n        }}\n    }}\n\n    private fun awaitDelivery(delivered: java.util.concurrent.CountDownLatch) {{\n        var interrupted = false\n        while (true) {{\n            try {{\n                delivered.await()\n                break\n            }} catch (_: InterruptedException) {{\n                interrupted = true\n            }}\n        }}\n        if (interrupted) Thread.currentThread().interrupt()\n    }}\n\n    fun performChange(action: String?, bind: String, value: JsonElement) {{\n        val resultSink = resultSink\n        val snapshot = runCatching {{\n            val valueJson = value.toString()\n            valueJson to CrepusStateStore.snapshotDraft(valueJson)\n        }}.getOrElse {{ error ->\n            resultSink(CrepusRustActions.queuedChangeError(error))\n            return\n        }}\n        val valueJson = snapshot.first\n        val sequence = CrepusStateStore.beginDraft(bind, snapshot.second)\n        executor.execute {{\n            val result = CrepusRustActions.dispatchQueuedChange(action ?: \"\", bind, valueJson)\n            val delivered = java.util.concurrent.CountDownLatch(1)\n            check(android.os.Handler(android.os.Looper.getMainLooper()).post {{\n                try {{\n                    resultSink(result)\n                }} finally {{\n                    try {{\n                        CrepusStateStore.clearDraft(bind, sequence)\n                    }} finally {{\n                        delivered.countDown()\n                    }}\n                }}\n            }}) {{ \"main looper unavailable\" }}\n            awaitDelivery(delivered)\n        }}\n    }}\n}}\n\n@OptIn(ExperimentalLayoutApi::class)\n@Composable\nfun {view_name}(modifier: Modifier = Modifier) {{\n{body}\n}}\n"
    );
    let source = if body.contains(".crepusMargin(") {
        let imports = "import androidx.compose.ui.layout.LayoutModifier\nimport androidx.compose.ui.layout.Measurable\nimport androidx.compose.ui.layout.MeasureResult\nimport androidx.compose.ui.layout.MeasureScope\nimport androidx.compose.ui.unit.Constraints\nimport androidx.compose.ui.unit.constrainWidth\nimport androidx.compose.ui.unit.constrainHeight\nimport androidx.compose.ui.unit.Dp\nimport androidx.compose.ui.unit.LayoutDirection\nimport kotlin.math.roundToInt\n";
        let helper = include_str!("compose_margin.kt");
        format!("{imports}{source}\n{helper}")
    } else {
        source
    };
    let mut extra_imports = String::new();
    for (used, import) in [
        (
            body.contains("crepusColor(") || body.contains("isSystemInDarkTheme()"),
            "import androidx.compose.foundation.isSystemInDarkTheme\n",
        ),
        (
            body.contains("MaterialTheme."),
            "import androidx.compose.material3.MaterialTheme\n",
        ),
        (
            body.contains("surfaceColorAtElevation("),
            "import androidx.compose.material3.surfaceColorAtElevation\n",
        ),
        (
            body.contains("TextButton("),
            "import androidx.compose.material3.TextButton\n",
        ),
    ] {
        if used {
            extra_imports.push_str(import);
        }
    }
    let source = format!("{extra_imports}{source}");
    let source = if body.contains("crepusColor(") {
        let helper = "\n@Composable\nprivate fun crepusColor(light: Long, dark: Long = light): Color =\n    if (isSystemInDarkTheme()) Color(dark) else Color(light)\n";
        format!("{source}{helper}")
    } else {
        source
    };
    if body.contains(".crepusLongPress(") {
        let imports = "import androidx.compose.foundation.gestures.awaitEachGesture\nimport androidx.compose.foundation.gestures.awaitFirstDown\nimport androidx.compose.foundation.gestures.awaitLongPressOrCancellation\nimport androidx.compose.ui.input.pointer.PointerEventPass\nimport androidx.compose.ui.input.pointer.pointerInput\nimport androidx.compose.ui.semantics.onLongClick\nimport androidx.compose.ui.semantics.semantics\n";
        let helper = r#"
private fun Modifier.crepusLongPress(action: String, allowConsumedDown: Boolean = false): Modifier = semantics {
    onLongClick { CrepusActions.perform(action); true }
}.pointerInput(action) {
    awaitEachGesture {
        // Native controls consume their own down event before this modifier's Main pass.
        val down = awaitFirstDown(requireUnconsumed = !allowConsumedDown)
        val longPress = awaitLongPressOrCancellation(down.id)
        if (longPress != null && (allowConsumedDown || !longPress.isConsumed)) {
            longPress.consume()
            CrepusActions.perform(action)
            do {
                val event = awaitPointerEvent(PointerEventPass.Initial)
                event.changes.forEach { it.consume() }
            } while (event.changes.any { it.pressed })
        }
    }
}
"#;
        format!("{webview_imports}{link_imports}{imports}{source}{helper}")
    } else {
        format!("{webview_imports}{link_imports}{source}")
    }
}

fn compose_nodes(nodes: &[ViewNode], indent: usize, scopes: &[ScopeBinding]) -> String {
    if nodes.len() == 1 {
        compose_child(&nodes[0], indent, ChildLayout::Modified("modifier"), scopes)
    } else {
        let pad = indent_str(indent);
        let inner = compose_children(nodes, indent + 1, scopes);
        format!("{pad}Column(modifier = modifier) {{\n{inner}\n{pad}}}")
    }
}

fn compose_arrangement(axis: StackAxis, spacing: f32, justify_content: Option<&str>) -> String {
    let alignment = match (axis, justify_content) {
        (StackAxis::Column, Some("center")) => Some("Alignment.CenterVertically"),
        (StackAxis::Column, Some("end")) => Some("Alignment.Bottom"),
        (StackAxis::Column, Some("between")) => return "Arrangement.SpaceBetween".to_string(),
        (StackAxis::Column, Some("around")) => return "Arrangement.SpaceAround".to_string(),
        (StackAxis::Column, Some("evenly")) => return "Arrangement.SpaceEvenly".to_string(),
        (StackAxis::Row, Some("center")) => Some("Alignment.CenterHorizontally"),
        (StackAxis::Row, Some("end")) => Some("Alignment.End"),
        (StackAxis::Row, Some("between")) => return "Arrangement.SpaceBetween".to_string(),
        (StackAxis::Row, Some("around")) => return "Arrangement.SpaceAround".to_string(),
        (StackAxis::Row, Some("evenly")) => return "Arrangement.SpaceEvenly".to_string(),
        _ => None,
    };
    if let Some(alignment) = alignment {
        format!("Arrangement.spacedBy({}, {alignment})", compose_dp(spacing))
    } else {
        format!("Arrangement.spacedBy({})", compose_dp(spacing))
    }
}

/// Where `items-*` places a stack's children across its axis.
fn compose_stack_alignment(axis: StackAxis, align_items: Option<&str>) -> Option<&'static str> {
    match (axis, align_items) {
        (StackAxis::Row, Some("center")) => Some("Alignment.CenterVertically"),
        (StackAxis::Row, Some("end")) => Some("Alignment.Bottom"),
        (StackAxis::Column, Some("center")) => Some("Alignment.CenterHorizontally"),
        (StackAxis::Column, Some("end")) => Some("Alignment.End"),
        _ => None,
    }
}

// A root modifier belongs to the group. Stack axis, flow alignment and inset decoration
// belong to each child actually emitted by a branch or loop, not to a wrapping Column.
#[derive(Clone, Copy)]
enum ChildLayout {
    Plain,
    Modified(&'static str),
    Stack(StackAxis),
    FlowRow(&'static str),
    InsetGroup,
    InsetRow,
    InsetCardContent,
}

impl ChildLayout {
    fn children(self, nodes: &[ViewNode], indent: usize, scopes: &[ScopeBinding]) -> String {
        nodes
            .iter()
            .map(|child| compose_child(child, indent, self, scopes))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn compose_node(node: &ViewNode, indent: usize, scopes: &[ScopeBinding]) -> String {
    compose_child(node, indent, ChildLayout::Plain, scopes)
}

fn compose_gesture_modifier(
    node: &ViewNode,
    base_modifier: Option<String>,
    scopes: &[ScopeBinding],
) -> Option<String> {
    let Some(action) = KOTLIN.long_press(node, scopes) else {
        return base_modifier;
    };
    let control = if matches!(node, ViewNode::Button { .. } | ViewNode::Toggle { .. }) {
        ", true"
    } else {
        ""
    };
    Some(format!(
        "{}.crepusLongPress({action}{control})",
        base_modifier.as_deref().unwrap_or("Modifier")
    ))
}

fn compose_child(
    node: &ViewNode,
    indent: usize,
    layout: ChildLayout,
    scopes: &[ScopeBinding],
) -> String {
    let pad = indent_str(indent);
    let mut base_modifier = match layout {
        ChildLayout::Modified(base) => {
            if let ViewNode::If { style, .. } | ViewNode::ForEach { style, .. } = node {
                let modifier = compose_modifier_chain(Some(base.to_string()), style.as_ref())
                    .unwrap_or_else(|| base.to_string());
                let inner = compose_node(node, indent + 1, scopes);
                let out = format!("{pad}Column(modifier = {modifier}) {{\n{inner}\n{pad}}}");
                return compose_content_color_wrapper(out, style.as_ref(), indent);
            }
            Some(base.to_string())
        }
        _ if matches!(node, ViewNode::If { .. } | ViewNode::ForEach { .. }) => None,
        ChildLayout::Plain | ChildLayout::Stack(_) | ChildLayout::InsetCardContent => None,
        ChildLayout::FlowRow(alignment) => Some(format!("Modifier.align({alignment})")),
        ChildLayout::InsetGroup => return compose_inset_group(node, indent, scopes),
        ChildLayout::InsetRow => {
            let row = compose_inset_row(node, indent, ChildLayout::Plain, scopes);
            return format!(
                "{pad}if (__crepusHasRow) {INSET_DIVIDER}\n{pad}__crepusHasRow = true\n{row}"
            );
        }
    };
    let title = match node {
        ViewNode::Stack {
            header,
            header_bind,
            header_scope_depth,
            style,
            ..
        } => {
            if !matches!(layout, ChildLayout::InsetCardContent) {
                base_modifier = compose_visibility(base_modifier, style.as_ref());
            }
            KOTLIN.header_text(
                header.as_deref(),
                header_bind.as_deref(),
                *header_scope_depth,
                scopes,
            )
        }
        _ => None,
    };
    // A parent-scope modifier (notably FlowRowScope.align) must stay on the outer layout.
    let title_modifier = title.as_ref().and_then(|_| base_modifier.take());
    let base_modifier = compose_gesture_modifier(node, base_modifier, scopes);
    match node {
        ViewNode::Text {
            content,
            bind,
            style,
            ..
        } => {
            let args = compose_text_args_with_base(style.as_ref(), base_modifier.clone());
            let text = KOTLIN.text_content(content, bind.as_deref(), style.as_ref(), scopes);
            format!("{pad}Text({text}{args})")
        }
        ViewNode::If {
            condition,
            then_children,
            else_children,
            ..
        } => {
            let condition = KOTLIN.model_bool(condition, scopes);
            let then_inner = layout.children(then_children, indent + 1, scopes);
            if let Some(else_children) = else_children {
                let else_inner = layout.children(else_children, indent + 1, scopes);
                format!("{pad}if ({condition}) {{\n{then_inner}\n{pad}}} else {{\n{else_inner}\n{pad}}}")
            } else {
                format!("{pad}if ({condition}) {{\n{then_inner}\n{pad}}}")
            }
        }
        ViewNode::ForEach {
            bind,
            item_name,
            item_body,
            ..
        } => compose_for_each(bind, item_name, item_body, indent, scopes, layout),
        ViewNode::Stack {
            axis,
            spacing,
            align_items,
            justify_content,
            style,
            children,
            ..
        } => {
            let wrap = *axis == StackAxis::Row
                && style.as_ref().and_then(|style| style.flex_wrap) == Some(true);
            let view = match (axis, wrap) {
                (StackAxis::Row, true) => "FlowRow",
                (StackAxis::Row, false) => "Row",
                (StackAxis::Column, _) => "Column",
            };
            let mut args = Vec::new();
            if let Some(modifier) = compose_surface_modifier(base_modifier, style.as_ref(), None) {
                args.push(format!("modifier = {modifier}"));
            }
            let spacing = finite_opt(*spacing).unwrap_or(8.0);
            let arrangement = match axis {
                StackAxis::Row => "horizontalArrangement",
                StackAxis::Column => "verticalArrangement",
            };
            args.push(format!(
                "{arrangement} = {}",
                compose_arrangement(*axis, spacing, justify_content.as_deref())
            ));
            // `items-*` aligns the children across the stack's axis.
            let alignment = compose_stack_alignment(*axis, align_items.as_deref());
            if wrap {
                args.push(format!(
                    "verticalArrangement = Arrangement.spacedBy({})",
                    compose_dp(spacing)
                ));
            } else if let Some(alignment) = alignment {
                let parameter = match axis {
                    StackAxis::Row => "verticalAlignment",
                    StackAxis::Column => "horizontalAlignment",
                };
                args.push(format!("{parameter} = {alignment}"));
            }
            let args = args.join(", ");
            let child_layout = if wrap {
                // Foundation 1.7 exposes alignment on FlowRowScope, not FlowRow itself.
                alignment.map_or(ChildLayout::Plain, ChildLayout::FlowRow)
            } else {
                ChildLayout::Stack(*axis)
            };
            let inner = child_layout.children(children, indent + 1, scopes);
            let out = format!("{pad}{view}({args}) {{\n{inner}\n{pad}}}");
            compose_section(out, title, title_modifier, style.as_ref(), 14, indent)
        }
        ViewNode::Button {
            label,
            label_parts,
            children,
            on_click,
            style,
            ..
        } => {
            let action = KOTLIN.action(on_click.as_deref(), style.as_ref(), scopes);
            // A button the template gives no background is a text button, as it is on iOS.
            let text_button = style
                .as_ref()
                .and_then(|style| style.background_color.as_ref())
                .is_none();
            let view = if text_button { "TextButton" } else { "Button" };
            let modifier = compose_button_args(style.as_ref(), base_modifier, text_button);
            // Content the template placed inside the button is what it shows; a button
            // of plain text shows that text. Only expand a sole child for a full-width
            // button or a flexible spacer that pushes a tag to the right edge.
            let content = if let [child] = children.as_slice() {
                let full_width = style
                    .as_ref()
                    .is_some_and(|s| s.width == Some(-1.0) || s.max_width == Some(-1.0));
                let flexible_row = matches!(child, ViewNode::Stack { axis: StackAxis::Row, children, .. }
                    if children.iter().any(|node| matches!(node, ViewNode::Spacer { size: None, .. })));
                let layout = if full_width || flexible_row {
                    ChildLayout::Modified("Modifier.fillMaxWidth()")
                } else {
                    ChildLayout::Plain
                };
                compose_child(child, indent + 1, layout, scopes)
            } else if children.is_empty() {
                format!(
                    "{}Text({})",
                    indent_str(indent + 1),
                    KOTLIN.label_text(label, label_parts, scopes)
                )
            } else {
                compose_children(children, indent + 1, scopes)
            };
            format!("{pad}{view}(onClick = {{ {action} }}{modifier}) {{\n{content}\n{pad}}}")
        }
        ViewNode::Toggle {
            label,
            bind,
            checked,
            on_change,
            style,
            ..
        }
        | ViewNode::Checkbox {
            label,
            bind,
            checked,
            on_change,
            style,
            ..
        } => {
            let modifier = compose_modifier_call_args(base_modifier, style.as_ref());
            let checked_value = bind
                .as_deref()
                .map(|bind| compose_draft("Bool", bind, scopes))
                .unwrap_or_else(|| bool_literal(*checked).to_string());
            let on_change = bind
                .as_deref()
                .map(|bind| {
                    compose_change(
                        on_change.as_deref(),
                        bind,
                        "JsonPrimitive(it)",
                        style.as_ref(),
                        scopes,
                    )
                })
                .unwrap_or_else(|| KOTLIN.action(on_change.as_deref(), style.as_ref(), scopes));
            format!(
                "{pad}Row{modifier} {{\n{}Text(\"{}\")\n{}Switch(checked = {checked_value}, onCheckedChange = {{ {on_change} }})\n{pad}}}",
                indent_str(indent + 1),
                KOTLIN.escape(label),
                indent_str(indent + 1)
            )
        }
        ViewNode::Slider {
            label,
            bind,
            value,
            min,
            max,
            step,
            on_change,
            style,
        } => {
            let (value, min, max, step) = super::shared::slider_values(*value, *min, *max, *step);
            let modifier = compose_modifier_call_args(base_modifier.clone(), style.as_ref());
            let steps = step
                .and_then(|step| {
                    let intervals = (max as f64 - min as f64) / step as f64;
                    let rounded = intervals.round();
                    // shortcut: limit native tick allocation; use custom snapping for larger grids.
                    ((2.0..=1000.0).contains(&rounded)
                        && (intervals - rounded).abs()
                            <= intervals.abs() * f32::EPSILON as f64 * 4.0)
                        .then(|| format!(", steps = {}", rounded as u32 - 1))
                })
                .unwrap_or_default();
            let label = label
                .as_deref()
                .map(|label| {
                    format!(
                        "{}Text(\"{}\")\n",
                        indent_str(indent + 1),
                        KOTLIN.escape(label)
                    )
                })
                .unwrap_or_default();
            let slider_value = bind
                .as_deref()
                .map(|bind| {
                    format!(
                        "{}.coerceIn({min:?}f, {max:?}f)",
                        compose_draft("Number", bind, scopes)
                    )
                })
                .unwrap_or_else(|| format!("{value:?}f"));
            let on_value_change = bind
                .as_deref()
                .map(|bind| {
                    compose_change(
                        on_change.as_deref(),
                        bind,
                        "JsonPrimitive(it)",
                        style.as_ref(),
                        scopes,
                    )
                })
                .unwrap_or_else(|| KOTLIN.action(on_change.as_deref(), style.as_ref(), scopes));
            format!(
                "{pad}Column{modifier} {{\n{label}{}Slider(value = {slider_value}, onValueChange = {{ {on_value_change} }}, valueRange = {min:?}f..{max:?}f{steps})\n{pad}}}",
                indent_str(indent + 1)
            )
        }
        ViewNode::Progress {
            label,
            value,
            max,
            style,
        } => {
            let (value, max) = super::shared::progress_values(*value, *max);
            let modifier = compose_modifier_call_args(base_modifier.clone(), style.as_ref());
            let label = label
                .as_deref()
                .map(|label| {
                    format!(
                        "{}Text(\"{}\")\n",
                        indent_str(indent + 1),
                        KOTLIN.escape(label)
                    )
                })
                .unwrap_or_default();
            format!(
                "{pad}Column{modifier} {{\n{label}{}LinearProgressIndicator(progress = {value:?}f / {max:?}f)\n{pad}}}",
                indent_str(indent + 1)
            )
        }
        ViewNode::Meter {
            label,
            value,
            min,
            max,
            style,
        } => {
            let progress = ViewNode::Progress {
                label: label.clone(),
                value: super::shared::meter_fraction(*value, *min, *max),
                max: 1.0,
                style: style.clone(),
            };
            compose_child(&progress, indent, layout, scopes)
        }
        ViewNode::Badge { label, style, .. } => {
            let args = compose_text_args_with_base(style.as_ref(), base_modifier.clone());
            format!("{pad}Text(\"{}\"{args})", KOTLIN.escape(label))
        }
        ViewNode::Divider { axis, style } => {
            let (name, base) = match axis {
                StackAxis::Row => {
                    let height = vertical_divider_height(
                        style.as_ref().and_then(|style| style.height),
                        style.as_ref().and_then(|style| style.max_height),
                    );
                    let base = base_modifier.unwrap_or_else(|| "Modifier".to_string());
                    (
                        "VerticalDivider",
                        Some(match height {
                            Some(height) => format!("{base}.height({height:?}.dp)"),
                            None => base,
                        }),
                    )
                }
                StackAxis::Column => ("HorizontalDivider", base_modifier),
            };
            let modifier = compose_modifier_call_args(base, style.as_ref());
            format!("{pad}{name}{modifier}")
        }
        ViewNode::Spacer { size, style } => {
            let base = compose_modifier_chain(base_modifier, style.as_ref())
                .unwrap_or_else(|| "Modifier".to_string());
            // Only Row and Column scopes give an unsized spacer the free space.
            match (layout, nonnegative_opt(*size)) {
                (ChildLayout::Stack(_), None) => {
                    format!("{pad}Spacer(modifier = {base}.weight(1f))")
                }
                (ChildLayout::Stack(StackAxis::Row), Some(size)) => {
                    format!("{pad}Spacer(modifier = {base}.width({size:?}.dp))")
                }
                (_, size) => format!(
                    "{pad}Spacer(modifier = {base}.height({:?}.dp))",
                    size.unwrap_or(8.0)
                ),
            }
        }
        ViewNode::Dropzone {
            label,
            style,
            children,
            ..
        } => {
            let modifier = compose_modifier_call_args(base_modifier.clone(), style.as_ref());
            let inner = if children.is_empty() {
                format!(
                    "{}Text(\"{}\")",
                    indent_str(indent + 1),
                    KOTLIN.escape(label)
                )
            } else {
                compose_children(children, indent + 1, scopes)
            };
            format!("{pad}Column{modifier} {{\n{inner}\n{pad}}}")
        }
        ViewNode::FilePicker {
            label,
            on_pick,
            style,
            ..
        } => {
            let modifier = compose_button_args(style.as_ref(), base_modifier, false);
            let action = KOTLIN.action(on_pick.as_deref(), style.as_ref(), scopes);
            format!(
                "{pad}Button(onClick = {{ {action} }}{modifier}) {{\n{}Text(\"{}\")\n{pad}}}",
                indent_str(indent + 1),
                KOTLIN.escape(label)
            )
        }
        ViewNode::Image {
            src,
            src_bind,
            alt,
            style,
            ..
        } => {
            let args = compose_text_args_with_base(style.as_ref(), base_modifier);
            let value = if alt.is_none() {
                src_bind
                    .as_ref()
                    .map(|bind| KOTLIN.model_text(bind, scopes))
            } else {
                None
            }
            .unwrap_or_else(|| format!("\"{}\"", KOTLIN.escape(alt.as_deref().unwrap_or(src))));
            format!("{pad}Text({value}{args})")
        }
        ViewNode::WebView { src, style } => {
            let modifier = compose_modifier_chain(base_modifier, style.as_ref())
                .unwrap_or_else(|| "Modifier".to_string());
            let src = KOTLIN.escape(src);
            format!(
                "{pad}AndroidView(factory = {{ context -> WebView(context).apply {{ webViewClient = WebViewClient(); settings.javaScriptEnabled = true; loadUrl(\"{src}\") }} }}, update = {{ webView -> if (webView.url != \"{src}\") webView.loadUrl(\"{src}\") }}, modifier = {modifier})"
            )
        }
        ViewNode::Scroll {
            axis,
            style,
            children,
            ..
        } => {
            let scroll = match axis {
                StackAxis::Row => "horizontalScroll",
                StackAxis::Column => "verticalScroll",
            };
            let base = format!(
                "{}.{scroll}(rememberScrollState())",
                base_modifier.as_deref().unwrap_or("Modifier")
            );
            let modifier = compose_modifier_chain(Some(base), style.as_ref());
            let view = match axis {
                StackAxis::Row => "Row",
                StackAxis::Column => "Column",
            };
            let inner = compose_children(children, indent + 1, scopes);
            format!(
                "{pad}{view}(modifier = {}) {{\n{inner}\n{pad}}}",
                modifier.unwrap_or_else(|| "Modifier".to_string())
            )
        }
        ViewNode::List {
            ordered,
            style,
            children,
        } => {
            let inset =
                style.as_ref().and_then(|style| style.list_style.as_deref()) == Some("inset");
            let list_modifier = compose_modifier_chain(base_modifier.clone(), style.as_ref())
                .unwrap_or_else(|| "Modifier".to_string());
            let list_modifier = if inset {
                format!("{list_modifier}.padding(horizontal = 16.dp)")
            } else {
                list_modifier
            };
            let modifier = format!(
                "(modifier = {list_modifier}, verticalArrangement = Arrangement.spacedBy({}))",
                if inset { "16.dp" } else { "0.dp" }
            );
            let rows = children
                .iter()
                .enumerate()
                .map(|(idx, child)| {
                    if *ordered {
                        format!(
                            "{}item {{\n{}Row {{\n{}Text(\"{}.\")\n{}\n{}}}\n{}}}",
                            indent_str(indent + 1),
                            indent_str(indent + 2),
                            indent_str(indent + 3),
                            idx + 1,
                            compose_node(child, indent + 3, scopes),
                            indent_str(indent + 2),
                            indent_str(indent + 1)
                        )
                    } else if inset {
                        compose_child(child, indent + 1, ChildLayout::InsetGroup, scopes)
                    } else {
                        format!(
                            "{}item {{\n{}\n{}}}",
                            indent_str(indent + 1),
                            compose_node(child, indent + 2, scopes),
                            indent_str(indent + 1)
                        )
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            format!("{pad}LazyColumn{modifier} {{\n{rows}\n{pad}}}")
        }
        ViewNode::ListItem {
            style, children, ..
        } => {
            let inner = compose_children(children, indent + 1, scopes);
            let modifier = compose_modifier_call_args(base_modifier, style.as_ref());
            format!("{pad}Column{modifier} {{\n{inner}\n{pad}}}")
        }
        ViewNode::Link {
            href,
            href_bind,
            style,
            children,
            ..
        } => {
            let inner = compose_children(children, indent + 1, scopes);
            let base = base_modifier.as_deref().unwrap_or("Modifier");
            let clickable = if href_bind.is_none() && href.is_empty() {
                base.to_string()
            } else {
                let error =
                    KOTLIN.escape(r#"{"ok":false,"action":"openUri","error":"cannot open URI"}"#);
                if let Some(bind) = href_bind {
                    let value = KOTLIN.model_text(bind, scopes);
                    format!("{base}.clickable(enabled = {value}.isNotEmpty()) {{ try {{ __crepusUriHandler.openUri({value}) }} catch (_: IllegalArgumentException) {{ CrepusActions.resultSink(\"{error}\") }} }}")
                } else {
                    format!("{base}.clickable {{ try {{ __crepusUriHandler.openUri(\"{}\") }} catch (_: IllegalArgumentException) {{ CrepusActions.resultSink(\"{error}\") }} }}", KOTLIN.escape(href))
                }
            };
            let modifier = compose_modifier_chain(Some(clickable), style.as_ref())
                .unwrap_or_else(|| base.to_string());
            let out = format!("{pad}Column(modifier = {modifier}) {{\n{inner}\n{pad}}}");
            compose_content_color_wrapper(out, style.as_ref(), indent)
        }
        ViewNode::SlotRotate { phrases, style, .. } => {
            let args = compose_text_args_with_base(style.as_ref(), base_modifier.clone());
            format!(
                "{pad}Text(\"{}\"{args})",
                KOTLIN.escape(phrases.first().map(String::as_str).unwrap_or(""))
            )
        }
        ViewNode::Input {
            placeholder,
            bind,
            multiline,
            secure,
            on_change,
            on_input,
            style,
            ..
        } => {
            // Native setters expose edits; both actions follow one binding update.
            let mut on_value_change = compose_change(
                on_change.as_deref(),
                bind,
                "JsonPrimitive(it)",
                style.as_ref(),
                scopes,
            );
            if let Some(action) = on_input.as_deref() {
                if !on_value_change.is_empty() {
                    on_value_change.push_str("; ");
                }
                on_value_change.push_str(&KOTLIN.action(Some(action), style.as_ref(), scopes));
            }
            let modifier = compose_modifier_param(base_modifier.clone(), style.as_ref());
            let secure_arg = if *secure {
                ", visualTransformation = PasswordVisualTransformation()"
            } else {
                ""
            };
            format!(
                "{pad}TextField(value = {}, onValueChange = {{ {on_value_change} }}, placeholder = {{ Text(\"{}\") }}, singleLine = {}{secure_arg}{modifier})",
                compose_draft("Text", bind, scopes),
                KOTLIN.escape(placeholder),
                bool_literal(!multiline),
            )
        }
        ViewNode::Picker {
            bind,
            options,
            on_change,
            style,
            ..
        } => {
            let modifier = compose_modifier_call_args(base_modifier.clone(), style.as_ref());
            let current = compose_draft("Text", bind, scopes);
            let inner = options
                .iter()
                .map(|option| {
                    let click = compose_change(
                        on_change.as_deref(),
                        bind,
                        &format!("JsonPrimitive(\"{}\")", KOTLIN.escape(&option.value)),
                        style.as_ref(),
                        scopes,
                    );
                    format!(
                        "{}FilterChip(selected = {current} == \"{}\", onClick = {{ {click} }}, label = {{ Text(\"{}\") }})",
                        indent_str(indent + 1),
                        KOTLIN.escape(&option.value),
                        KOTLIN.escape(&option.label)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            format!("{pad}FlowRow{modifier} {{\n{inner}\n{pad}}}")
        }
        ViewNode::Tabs {
            bind,
            tabs,
            on_change,
            style,
            ..
        } => {
            let modifier = compose_modifier_param(base_modifier.clone(), style.as_ref());
            let current = compose_draft("Text", bind, scopes);
            let items = tabs
                .iter()
                .map(|tab| {
                    let click = compose_change(
                        on_change.as_deref(),
                        bind,
                        &format!("JsonPrimitive(\"{}\")", KOTLIN.escape(&tab.value)),
                        style.as_ref(),
                        scopes,
                    );
                    format!(
                        "{}NavigationBarItem(selected = {current} == \"{}\", onClick = {{ {click} }}, icon = {{}}, label = {{ Text(\"{}\") }})",
                        indent_str(indent + 3),
                        KOTLIN.escape(&tab.value),
                        KOTLIN.escape(&tab.label)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            let pages = tabs
                .iter()
                .map(|tab| {
                    let content = compose_children(&tab.children, indent + 3, scopes);
                    format!(
                        "{}if ({current} == \"{}\") {{\n{content}\n{}}}",
                        indent_str(indent + 2),
                        KOTLIN.escape(&tab.value),
                        indent_str(indent + 2)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            format!(
                "{pad}Scaffold(bottomBar = {{\n{}NavigationBar {{\n{items}\n{}}}\n{}}}{modifier}) {{ innerPadding ->\n{}Column(modifier = Modifier.padding(innerPadding)) {{\n{pages}\n{}}}\n{pad}}}",
                indent_str(indent + 1),
                indent_str(indent + 2),
                indent_str(indent + 1),
                indent_str(indent + 1),
                indent_str(indent + 2)
            )
        }
    }
}

/// A loop over a model list. Each emitted child keeps its surrounding layout.
fn compose_for_each(
    bind: &str,
    item_name: &str,
    item_body: &[ViewNode],
    indent: usize,
    scopes: &[ScopeBinding],
    layout: ChildLayout,
) -> String {
    let pad = indent_str(indent);
    let binding = KOTLIN.loop_binding(item_name, scopes);
    let item_var = &binding.variable;
    let index_var = KOTLIN.identifier(&format!("{}__crepusIndex", item_var.trim_matches('`')));
    let items = KOTLIN.model_items(bind, scopes);
    let path_var = KOTLIN.binding_path_var(item_var);
    let path = KOTLIN.binding_path(bind, scopes);
    let mut child_scopes = scopes.to_vec();
    child_scopes.push(binding.clone());
    let inner = layout.children(item_body, indent + 1, &child_scopes);
    format!(
        "{pad}{items}.forEachIndexed {{ {index_var}, {item_var} ->\n{}val {path_var} = {path} + \".\" + {index_var}.toString()\n{inner}\n{pad}}}",
        indent_str(indent + 1)
    )
}

fn compose_change(
    on_change: Option<&str>,
    bind: &str,
    value: &str,
    style: Option<&ViewStyle>,
    scopes: &[ScopeBinding],
) -> String {
    let bind = bind.trim();
    if bind.is_empty() {
        return KOTLIN.action(on_change, style, scopes);
    }
    let action = on_change
        .map(|action| KOTLIN.handler_text(action, style, scopes))
        .unwrap_or_else(|| KOTLIN.null.to_string());
    format!(
        "CrepusActions.performChange({}, {}, {})",
        action,
        KOTLIN.binding_path(bind, scopes),
        value
    )
}

/// A section title sits above the styled content, but shares its visibility.
fn compose_section(
    content: String,
    title: Option<String>,
    title_modifier: Option<String>,
    style: Option<&ViewStyle>,
    title_size: u8,
    indent: usize,
) -> String {
    let content = compose_content_color_wrapper(content, style, indent);
    let Some(title) = title else {
        return content;
    };
    let modifier = title_modifier
        .map(|modifier| format!("modifier = {modifier}, "))
        .unwrap_or_default();
    let pad = indent_str(indent);
    let inner = content
        .lines()
        .map(|line| format!("{}{line}", indent_str(1)))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "{pad}Column({modifier}verticalArrangement = Arrangement.spacedBy(8.dp)) {{\n{}Text({title}, fontSize = {title_size}.0.sp, fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.onSurfaceVariant)\n{inner}\n{pad}}}",
        indent_str(indent + 1)
    )
}

fn compose_content_color_wrapper(out: String, style: Option<&ViewStyle>, indent: usize) -> String {
    let Some(color) = style.and_then(|style| {
        compose_adaptive_color(
            style.foreground_color.as_deref(),
            style.foreground_color_dark.as_deref(),
            "LocalContentColor.current",
        )
    }) else {
        return out;
    };
    let pad = indent_str(indent);
    let inner = out
        .lines()
        .map(|line| format!("{}{}", indent_str(1), line))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "{pad}CompositionLocalProvider(LocalContentColor provides {color}) {{\n{inner}\n{pad}}}"
    )
}

fn compose_children(children: &[ViewNode], indent: usize, scopes: &[ScopeBinding]) -> String {
    ChildLayout::Plain.children(children, indent, scopes)
}

fn compose_text_args_with_base(style: Option<&ViewStyle>, base: Option<String>) -> String {
    let mut args = Vec::new();
    if let Some(modifier) = compose_modifier_chain(base, style) {
        args.push(format!("modifier = {modifier}"));
    }
    if let Some(style) = style {
        if let Some(size) = finite_opt(style.font_size) {
            args.push(format!("fontSize = {size:?}.sp"));
        }
        if let Some(weight) = style.font_weight {
            args.push(format!("fontWeight = {}", compose_font_weight(weight)));
        }
        let family = match style.font_family.as_deref() {
            Some("sans") => Some("SansSerif"),
            Some("serif") => Some("Serif"),
            Some("mono") => Some("Monospace"),
            _ => None,
        };
        if let Some(family) = family {
            args.push(format!("fontFamily = FontFamily.{family}"));
        }
        if let Some(spacing) = finite_opt(style.letter_spacing) {
            args.push(format!("letterSpacing = {spacing:?}.sp"));
        }
        if let Some(color) = compose_adaptive_color(
            style.foreground_color.as_deref(),
            style.foreground_color_dark.as_deref(),
            "Color.Unspecified",
        ) {
            args.push(format!("color = {color}"));
        }
        if let Some(align) = compose_text_align(style.text_align.as_deref()) {
            args.push(format!("textAlign = {align}"));
        }
        if style.italic == Some(true) {
            args.push("fontStyle = FontStyle.Italic".to_string());
        }
        if style.underline == Some(true) && style.strikethrough == Some(true) {
            args.push(
                "textDecoration = TextDecoration.combine(listOf(TextDecoration.Underline, TextDecoration.LineThrough))"
                    .to_string(),
            );
        } else if style.underline == Some(true) {
            args.push("textDecoration = TextDecoration.Underline".to_string());
        } else if style.strikethrough == Some(true) {
            args.push("textDecoration = TextDecoration.LineThrough".to_string());
        }
        if let Some(line_height) = finite_opt(style.line_height).and_then(|line_height| {
            finite_opt(Some(
                line_height * finite_opt(style.font_size).unwrap_or(16.0),
            ))
        }) {
            args.push(format!("lineHeight = {line_height:?}.sp"));
        }
        if let Some(lines) = text_line_limit(style) {
            args.push(format!("maxLines = {lines}"));
            let overflow = if style.text_overflow.as_deref() == Some("clip") {
                "Clip"
            } else {
                "Ellipsis"
            };
            args.push(format!("overflow = TextOverflow.{overflow}"));
        }
    }
    if args.is_empty() {
        String::new()
    } else {
        format!(", {}", args.join(", "))
    }
}

fn compose_modifier_call_args(base: Option<String>, style: Option<&ViewStyle>) -> String {
    compose_modifier_chain(base, style)
        .map(|modifier| format!("(modifier = {modifier})"))
        .unwrap_or_else(|| "()".to_string())
}

fn compose_modifier_param(base: Option<String>, style: Option<&ViewStyle>) -> String {
    compose_modifier_chain(base, style)
        .map(|modifier| format!(", modifier = {modifier}"))
        .unwrap_or_default()
}

fn compose_button_args(
    style: Option<&ViewStyle>,
    mut base: Option<String>,
    text_button: bool,
) -> String {
    let mut args = Vec::new();
    if let Some(style) = style {
        let mut modifier_style = style.clone();
        modifier_style.background_color = None;
        modifier_style.background_color_dark = None;
        modifier_style.foreground_color = None;
        modifier_style.foreground_color_dark = None;
        modifier_style.padding = None;
        modifier_style.padding_horizontal = None;
        modifier_style.padding_vertical = None;
        modifier_style.padding_top = None;
        modifier_style.padding_bottom = None;
        modifier_style.padding_left = None;
        modifier_style.padding_right = None;
        if let Some(modifier) = compose_modifier_chain(base.take(), Some(&modifier_style)) {
            args.push(format!("modifier = {modifier}"));
        }
        let factory = if text_button {
            "textButtonColors"
        } else {
            "buttonColors"
        };
        let mut colors = Vec::new();
        for (slot, light, dark) in [
            (
                "containerColor",
                &style.background_color,
                &style.background_color_dark,
            ),
            (
                "contentColor",
                &style.foreground_color,
                &style.foreground_color_dark,
            ),
        ] {
            if let Some(color) = compose_adaptive_color(
                light.as_deref(),
                dark.as_deref(),
                &format!("ButtonDefaults.{factory}().{slot}"),
            ) {
                colors.push(format!("{slot} = {color}"));
            }
        }
        if !colors.is_empty() {
            args.push(format!(
                "colors = ButtonDefaults.{factory}({})",
                colors.join(", ")
            ));
        }
        if !text_button && !colors.is_empty() {
            args.push(
                "elevation = ButtonDefaults.buttonElevation(defaultElevation = 0.dp, pressedElevation = 0.dp, focusedElevation = 0.dp, hoveredElevation = 0.dp, disabledElevation = 0.dp)"
                    .to_string(),
            );
        }
        if let Some(radius) = finite_opt(style.corner_radius) {
            args.push(format!(
                "shape = RoundedCornerShape({})",
                compose_dp(radius)
            ));
        }
        if let Some(padding) = compose_button_content_padding(style) {
            args.push(format!("contentPadding = {padding}"));
        }
    }
    if let Some(modifier) = base {
        args.push(format!("modifier = {modifier}"));
    }
    if args.is_empty() {
        String::new()
    } else {
        format!(", {}", args.join(", "))
    }
}

fn compose_button_content_padding(style: &ViewStyle) -> Option<String> {
    if let Some(value) = nonnegative_opt(style.padding) {
        return Some(format!("PaddingValues({})", compose_dp(value)));
    }
    let horizontal = nonnegative_opt(style.padding_horizontal);
    let vertical = nonnegative_opt(style.padding_vertical);
    if horizontal.is_some() || vertical.is_some() {
        return Some(format!(
            "PaddingValues(horizontal = {}, vertical = {})",
            compose_dp(horizontal.unwrap_or(0.0)),
            compose_dp(vertical.unwrap_or(0.0))
        ));
    }
    let top = nonnegative_opt(style.padding_top);
    let bottom = nonnegative_opt(style.padding_bottom);
    let left = nonnegative_opt(style.padding_left);
    let right = nonnegative_opt(style.padding_right);
    if top.is_some() || bottom.is_some() || left.is_some() || right.is_some() {
        return Some(format!(
            "PaddingValues(start = {}, top = {}, end = {}, bottom = {})",
            compose_dp(left.unwrap_or(0.0)),
            compose_dp(top.unwrap_or(0.0)),
            compose_dp(right.unwrap_or(0.0)),
            compose_dp(bottom.unwrap_or(0.0))
        ));
    }
    None
}

fn compose_visibility(base: Option<String>, style: Option<&ViewStyle>) -> Option<String> {
    if style.is_some_and(|style| style.hidden == Some(true)) {
        Some(format!(
            "{}.alpha(0f)",
            base.as_deref().unwrap_or("Modifier")
        ))
    } else {
        base
    }
}

fn compose_modifier_chain(base: Option<String>, style: Option<&ViewStyle>) -> Option<String> {
    compose_surface_modifier(compose_visibility(base, style), style, None)
}

fn compose_surface_modifier(
    base: Option<String>,
    style: Option<&ViewStyle>,
    default_background: Option<&str>,
) -> Option<String> {
    let mut modifier = base.unwrap_or_else(|| "Modifier".to_string());
    let mut used = modifier != "Modifier";
    if let Some(style) = style {
        for (value, negative) in compose_spacing_values(style, "margin") {
            let operation = if negative { "crepusMargin" } else { "padding" };
            modifier.push_str(&format!(".{operation}({value})"));
            used = true;
        }
        let width = finite_opt(style.width);
        let height = finite_opt(style.height);
        let min_width = finite_opt(style.min_width);
        let max_width = finite_opt(style.max_width);
        let min_height = finite_opt(style.min_height);
        let max_height = finite_opt(style.max_height);
        if width == Some(-1.0) && height == Some(-1.0) {
            modifier.push_str(".fillMaxSize()");
            used = true;
        } else {
            if width == Some(-1.0) || max_width == Some(-1.0) {
                modifier.push_str(".fillMaxWidth()");
                used = true;
            } else if let Some(width) = width.filter(|v| *v > 0.0) {
                modifier.push_str(&format!(".width({})", compose_dp(width)));
                used = true;
            }
            if min_width.is_some() || max_width.is_some() {
                modifier.push_str(&format!(
                    ".widthIn(min = {}, max = {})",
                    compose_dp_or_unspecified(min_width),
                    compose_dp_or_unspecified(max_width)
                ));
                used = true;
            }
            if height == Some(-1.0) || max_height == Some(-1.0) {
                modifier.push_str(".fillMaxHeight()");
                used = true;
            } else if let Some(height) = height.filter(|v| *v > 0.0) {
                modifier.push_str(&format!(".height({})", compose_dp(height)));
                used = true;
            }
            if min_height.is_some() || max_height.is_some() {
                modifier.push_str(&format!(
                    ".heightIn(min = {}, max = {})",
                    compose_dp_or_unspecified(min_height),
                    compose_dp_or_unspecified(max_height)
                ));
                used = true;
            }
        }
        let background = compose_adaptive_color(
            style.background_color.as_deref(),
            style.background_color_dark.as_deref(),
            default_background.unwrap_or("Color.Transparent"),
        )
        .or_else(|| default_background.map(str::to_string));
        if let Some(color) = background {
            if let Some(radius) = finite_opt(style.corner_radius) {
                modifier.push_str(&format!(
                    ".clip(RoundedCornerShape({}))",
                    compose_dp(radius)
                ));
            }
            modifier.push_str(&format!(".background({color})"));
            used = true;
        }
        if let Some(width) = finite_opt(style.border_width) {
            let color = style
                .border_color
                .as_deref()
                .map(compose_hex_argb)
                .unwrap_or_else(|| "FF888888".to_string());
            let radius = finite_opt(style.corner_radius).unwrap_or(0.0);
            modifier.push_str(&format!(
                ".border({}, Color(0x{color}), RoundedCornerShape({}))",
                compose_dp(width),
                compose_dp(radius)
            ));
            used = true;
        }
        for (value, _) in compose_spacing_values(style, "padding") {
            modifier.push_str(&format!(".padding({value})"));
            used = true;
        }
        if let Some(opacity) = finite_opt(style.opacity) {
            modifier.push_str(&format!(".alpha({opacity:.3}f)"));
            used = true;
        }
        let translate_x = finite_opt(style.translate_x);
        let translate_y = finite_opt(style.translate_y);
        if translate_x.is_some() || translate_y.is_some() {
            modifier.push_str(&format!(
                ".offset(x = {}, y = {})",
                compose_dp(translate_x.unwrap_or(0.0)),
                compose_dp(translate_y.unwrap_or(0.0))
            ));
            used = true;
        }
        if let Some(rotate) = finite_opt(style.rotate) {
            modifier.push_str(&format!(".rotate({rotate:.1}f)"));
            used = true;
        }
        let scale_x = finite_opt(style.scale_x);
        let scale_y = finite_opt(style.scale_y);
        if scale_x.is_some() || scale_y.is_some() {
            modifier.push_str(&format!(
                ".scale(scaleX = {:.3}f, scaleY = {:.3}f)",
                scale_x.unwrap_or(1.0),
                scale_y.unwrap_or(1.0)
            ));
            used = true;
        }
    }
    used.then_some(modifier)
}

// Kotlin has no Long.dp; large integral values need a floating-point literal.
fn compose_dp(value: f32) -> String {
    let number_value = f64::from(value);
    let number = if number_value >= f64::from(i32::MIN) && number_value <= f64::from(i32::MAX) {
        value.to_string()
    } else {
        format!("{value:?}")
    };
    format!("{number}.dp")
}

fn compose_dp_or_unspecified(value: Option<f32>) -> String {
    finite_opt(value)
        .filter(|value| *value > 0.0)
        .map(compose_dp)
        .unwrap_or_else(|| "androidx.compose.ui.unit.Dp.Unspecified".to_string())
}

fn compose_spacing_values(style: &ViewStyle, kind: &str) -> Vec<(String, bool)> {
    let (all, horizontal, vertical, top, bottom, left, right) = if kind == "padding" {
        (
            style.padding,
            style.padding_horizontal,
            style.padding_vertical,
            style.padding_top,
            style.padding_bottom,
            style.padding_left,
            style.padding_right,
        )
    } else {
        (
            style.margin,
            style.margin_horizontal,
            style.margin_vertical,
            style.margin_top,
            style.margin_bottom,
            style.margin_left,
            style.margin_right,
        )
    };
    let filter: fn(Option<f32>) -> Option<f32> = if kind == "padding" {
        nonnegative_opt
    } else {
        finite_opt
    };
    let all = filter(all);
    let horizontal = filter(horizontal);
    let vertical = filter(vertical);
    let top = filter(top);
    let bottom = filter(bottom);
    let left = filter(left);
    let right = filter(right);
    let mut out = Vec::new();
    if let Some(value) = all {
        out.push((compose_dp(value), value < 0.0));
    }
    if horizontal.is_some() || vertical.is_some() {
        out.push((
            format!(
                "horizontal = {}, vertical = {}",
                compose_dp(horizontal.unwrap_or(0.0)),
                compose_dp(vertical.unwrap_or(0.0))
            ),
            horizontal.is_some_and(|v| v < 0.0) || vertical.is_some_and(|v| v < 0.0),
        ));
    }
    if top.is_some() || bottom.is_some() || left.is_some() || right.is_some() {
        out.push((
            format!(
                "start = {}, top = {}, end = {}, bottom = {}",
                compose_dp(left.unwrap_or(0.0)),
                compose_dp(top.unwrap_or(0.0)),
                compose_dp(right.unwrap_or(0.0)),
                compose_dp(bottom.unwrap_or(0.0))
            ),
            [left, top, right, bottom]
                .into_iter()
                .flatten()
                .any(|v| v < 0.0),
        ));
    }
    out
}

fn compose_text_align(value: Option<&str>) -> Option<&'static str> {
    match value {
        Some("center") => Some("TextAlign.Center"),
        Some("right") | Some("end") | Some("trailing") => Some("TextAlign.End"),
        Some("justify") => Some("TextAlign.Justify"),
        Some("left") | Some("start") | Some("leading") => Some("TextAlign.Start"),
        _ => None,
    }
}

fn compose_font_weight(weight: u16) -> &'static str {
    match weight {
        0..=199 => "FontWeight.Thin",
        200..=299 => "FontWeight.ExtraLight",
        300..=399 => "FontWeight.Light",
        400..=499 => "FontWeight.Normal",
        500..=599 => "FontWeight.Medium",
        600..=699 => "FontWeight.SemiBold",
        700..=799 => "FontWeight.Bold",
        800..=899 => "FontWeight.ExtraBold",
        _ => "FontWeight.Black",
    }
}

const INSET_DIVIDER: &str = "HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)";

/// One row of an inset list on Compose, with the insets a list row keeps on iOS.
fn compose_inset_row(
    node: &ViewNode,
    indent: usize,
    layout: ChildLayout,
    scopes: &[ScopeBinding],
) -> String {
    let pad = indent_str(indent);
    let content = compose_child(node, indent + 1, layout, scopes);
    format!("{pad}Column(modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp)) {{\n{content}\n{pad}}}")
}

/// One group of an inset list: its rows in a rounded card, separated by hairlines,
/// under the stack's header.
fn compose_inset_group(node: &ViewNode, indent: usize, scopes: &[ScopeBinding]) -> String {
    let pad = indent_str(indent);
    let (title, group_children, style) = match node {
        ViewNode::Stack {
            axis: StackAxis::Column,
            spacing: None,
            align_items: None,
            justify_content: None,
            header,
            header_bind,
            header_scope_depth,
            style,
            children,
            ..
        } => (
            KOTLIN.header_text(
                header.as_deref(),
                header_bind.as_deref(),
                *header_scope_depth,
                scopes,
            ),
            Some(children.as_slice()),
            style.as_ref(),
        ),
        ViewNode::Stack { style, .. }
        | ViewNode::Text { style, .. }
        | ViewNode::If { style, .. }
        | ViewNode::ForEach { style, .. }
        | ViewNode::Button { style, .. }
        | ViewNode::Toggle { style, .. }
        | ViewNode::Checkbox { style, .. }
        | ViewNode::Slider { style, .. }
        | ViewNode::Progress { style, .. }
        | ViewNode::Meter { style, .. }
        | ViewNode::Badge { style, .. }
        | ViewNode::Divider { style, .. }
        | ViewNode::Spacer { style, .. }
        | ViewNode::Dropzone { style, .. }
        | ViewNode::FilePicker { style, .. }
        | ViewNode::Image { style, .. }
        | ViewNode::Link { style, .. }
        | ViewNode::WebView { style, .. }
        | ViewNode::Scroll { style, .. }
        | ViewNode::List { style, .. }
        | ViewNode::ListItem { style, .. }
        | ViewNode::SlotRotate { style, .. }
        | ViewNode::Input { style, .. }
        | ViewNode::Picker { style, .. }
        | ViewNode::Tabs { style, .. } => (None, None, style.as_ref()),
    };
    // An explicit stack stays in one padded row. Only its visibility moves to the card.
    let (group_style, gesture) = if group_children.is_some() {
        (style, compose_gesture_modifier(node, None, scopes))
    } else {
        (None, None)
    };
    let (base, title_modifier) = if title.is_some() {
        (gesture, compose_visibility(None, style))
    } else {
        (compose_visibility(gesture, style), None)
    };
    let mut card_style = group_style.cloned().unwrap_or_default();
    card_style.corner_radius = finite_opt(card_style.corner_radius).or(Some(12.0));
    let modifier = compose_surface_modifier(
        base,
        Some(&card_style),
        Some("MaterialTheme.colorScheme.surfaceColorAtElevation(3.dp)"),
    )
    .unwrap_or_else(|| "Modifier".to_string());
    let row_pad = indent_str(indent + 2);
    let rows = match group_children {
        // Unlike stacks, other nodes apply visibility in their own modifier chain.
        None if !matches!(node, ViewNode::Stack { .. })
            && style.is_some_and(|style| style.hidden == Some(true)) =>
        {
            let mut content = node.clone();
            if let Some(style) = content.style_mut() {
                style.hidden = None;
            }
            compose_inset_row(&content, indent + 2, ChildLayout::InsetCardContent, scopes)
        }
        None => compose_inset_row(node, indent + 2, ChildLayout::InsetCardContent, scopes),
        Some(children)
            if children
                .iter()
                .any(|child| matches!(child, ViewNode::If { .. } | ViewNode::ForEach { .. })) =>
        {
            // Every item of a loop is a row of its own. A skipped branch or an empty
            // loop must not advance the divider position, even across sibling loops.
            let rows = ChildLayout::InsetRow.children(children, indent + 2, scopes);
            format!("{row_pad}var __crepusHasRow = false\n{rows}")
        }
        Some(children) => children
            .iter()
            .map(|child| compose_inset_row(child, indent + 2, ChildLayout::Plain, scopes))
            .collect::<Vec<_>>()
            .join(&format!("\n{row_pad}{INSET_DIVIDER}\n")),
    };
    let card_pad = indent_str(indent + 1);
    let card = format!("{card_pad}Column(modifier = {modifier}) {{\n{rows}\n{card_pad}}}");
    let group = compose_section(card, title, title_modifier, group_style, 12, indent + 1);
    format!("{pad}item {{\n{group}\n{pad}}}")
}

/// A colour that follows the system appearance when the template names a dark variant.
fn compose_adaptive_color(
    light: Option<&str>,
    dark: Option<&str>,
    fallback: &str,
) -> Option<String> {
    match (light, dark) {
        (Some(light), Some(dark)) => Some(format!(
            "crepusColor(0x{}, 0x{})",
            compose_hex_argb(light),
            compose_hex_argb(dark)
        )),
        (Some(light), None) => Some(format!("Color(0x{})", compose_hex_argb(light))),
        (None, Some(dark)) => Some(format!(
            "if (isSystemInDarkTheme()) Color(0x{}) else {fallback}",
            compose_hex_argb(dark)
        )),
        (None, None) => None,
    }
}

fn compose_hex_argb(color: &str) -> String {
    let trimmed = color.trim_start_matches('#');
    match trimmed.len() {
        6 if trimmed.bytes().all(|byte| byte.is_ascii_hexdigit()) => {
            format!("FF{}", trimmed.to_ascii_uppercase())
        }
        8 if trimmed.bytes().all(|byte| byte.is_ascii_hexdigit()) => {
            format!("{}{}", &trimmed[6..], &trimmed[..6]).to_ascii_uppercase()
        }
        _ => crate::colors::resolve_rgba(color)
            .map(|[r, g, b, a]| {
                format!(
                    "{:02X}{:02X}{:02X}{:02X}",
                    (a * 255.0).round() as u8,
                    (r * 255.0).round() as u8,
                    (g * 255.0).round() as u8,
                    (b * 255.0).round() as u8
                )
            })
            .unwrap_or_else(|| "FF888888".to_string()),
    }
}

fn compose_draft(kind: &str, bind: &str, scopes: &[ScopeBinding]) -> String {
    let bind = bind.trim();
    let fallback = match kind {
        "Bool" => KOTLIN.model_bool(bind, scopes),
        "Number" => KOTLIN.model_number(bind, scopes),
        _ => KOTLIN.model_text(bind, scopes),
    };
    if bind.is_empty() {
        return fallback;
    }
    format!(
        "CrepusStateStore.draft{kind}({}) {{ {fallback} }}",
        KOTLIN.binding_path(bind, scopes)
    )
}

#[cfg(test)]
mod layout_tests {
    use super::generate_compose;
    use crepuscularity_core::TemplateContext;

    fn generated(template: &str) -> String {
        let ir = crate::render_template_to_ir(template, &TemplateContext::new()).unwrap();
        generate_compose(&ir, "Screen")
    }

    #[test]
    fn flow_rows_align_each_emitted_child_in_the_flow_scope() {
        for (class, alignment) in [
            ("items-center", "CenterVertically"),
            ("items-end", "Bottom"),
        ] {
            let output = generated(&format!(
                "div flex-row flex-wrap {class} gap-2\n  span p-1 \"Label\"\n  if {{show}}\n    for tag in {{tags}}\n      span \"{{tag}}\"\n  section header=\"Title\"\n    span \"Body\""
            ));
            let flow = output
                .lines()
                .find(|line| line.trim_start().starts_with("FlowRow("))
                .unwrap();
            assert!(flow.contains("verticalArrangement = Arrangement.spacedBy(8.dp)"));
            assert!(!flow.contains("verticalAlignment"), "{flow}");
            let modifier = format!("Modifier.align(Alignment.{alignment})");
            assert!(output.contains(&format!(
                "Text(\"Label\", modifier = {modifier}.padding(4.dp)"
            )));
            assert!(output.contains(&format!(
                "Column(modifier = {modifier}, verticalArrangement"
            )));
            assert_eq!(output.matches(&modifier).count(), 3, "{output}");
        }
        let row = generated("hstack items-center\n  span \"Label\"");
        assert!(row.contains("verticalAlignment = Alignment.CenterVertically"));
        assert!(!row.contains("Modifier.align("));
    }

    #[test]
    fn hidden_sections_hide_the_title_but_style_only_the_body() {
        for template in [
            "div\n  section hidden m-1 p-2 bg-white header=\"Hidden\"\n    span \"Body\"",
            "list inset\n  section hidden m-1 p-2 bg-white header=\"Hidden\"\n    span \"Body\"",
        ] {
            let output = generated(template);
            let (before, body) = output.split_once("Text(\"Hidden\"").unwrap();
            assert!(before.contains("Column(modifier = Modifier.alpha(0f), verticalArrangement"));
            assert!(!before.contains(".background("));
            assert!(body.contains("Column(modifier = Modifier.padding(4.dp)"));
            assert!(body.contains(".background(Color(0xFFFFFFFF)).padding(8.dp)"));
            assert_eq!(output.matches(".alpha(0f)").count(), 1);
        }
    }

    #[test]
    fn button_and_nested_long_presses_resolve_the_loop_item() {
        let output = generated(concat!(
            "for item in {items}\n",
            "  button @click=\"tap:{item.id}\" @longpress=\"hold:{item.id}\"\n",
            "    hstack @longpress=\"choose:{item.id}\"\n",
            "      span \"{item.label}\""
        ));
        for action in ["hold", "choose"] {
            assert!(output.contains(&format!(
                ".crepusLongPress(\"{action}:\" + CrepusStateStore.text(\"item.id\", scopeName = \"item\", scope = "
            )), "{output}");
        }
        assert!(
            output.contains("CrepusActions.perform(\"tap:\" + CrepusStateStore.text(\"item.id\"")
        );
        assert!(!output.contains("{item.id}"));
    }

    #[test]
    fn ordinary_button_labels_and_fixed_spacers_keep_their_intrinsic_width() {
        let output = generated(concat!(
            "hstack\n  button\n    span \"First\"\n  button\n    span \"Second\"\n",
            "  button\n    hstack\n      spacer size=12\n      span \"Third\""
        ));
        assert!(output.contains("Text(\"First\")") && output.contains("Text(\"Second\")"));
        assert!(output.contains("Spacer(modifier = Modifier.width(12.0.dp))"));
        assert!(!output.contains(".fillMaxWidth()"));
        let expanded = generated(concat!(
            "div\n  button w-full\n    span \"Wide\"\n",
            "  button\n    hstack\n      spacer\n      span \"Tag\""
        ));
        assert!(expanded.contains("Text(\"Wide\", modifier = Modifier.fillMaxWidth())"));
        assert!(expanded.contains("Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement"));
        assert!(expanded.contains("Spacer(modifier = Modifier.weight(1f))"));
    }

    #[test]
    fn button_spacers_keep_the_nearest_stack_axis_through_loops_and_branches() {
        let output = generated(concat!(
            "button\n  hstack\n    span \"Label\"\n",
            "    for item in {items}\n      if {item.visible}\n",
            "        spacer size=12\n      else\n        spacer\n",
            "      span \"{item.label}\"\n",
            "    vstack\n      if {show}\n        spacer size=6\n      else\n        spacer"
        ));
        let spacers = output
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("Spacer("))
            .collect::<Vec<_>>();
        assert_eq!(
            spacers,
            [
                "Spacer(modifier = Modifier.width(12.0.dp))",
                "Spacer(modifier = Modifier.weight(1f))",
                "Spacer(modifier = Modifier.height(6.0.dp))",
                "Spacer(modifier = Modifier.weight(1f))",
            ]
        );
    }

    #[test]
    fn dark_only_styles_use_each_light_appearance_default() {
        let output = generated(concat!(
            "div dark:text-red-500 dark:bg-black\n",
            "  span dark:text-white \"Warning\"\n",
            "  button dark:bg-white dark:text-black\n    \"Open\"\n",
            "  button bg-white dark:text-black\n    \"Save\""
        ));
        for expected in [
            "import androidx.compose.foundation.isSystemInDarkTheme",
            "LocalContentColor provides if (isSystemInDarkTheme()) Color(0xFFFB2C36) else LocalContentColor.current",
            ".background(if (isSystemInDarkTheme()) Color(0xFF000000) else Color.Transparent)",
            "color = if (isSystemInDarkTheme()) Color(0xFFFFFFFF) else Color.Unspecified",
            "ButtonDefaults.textButtonColors(containerColor = if (isSystemInDarkTheme()) Color(0xFFFFFFFF) else ButtonDefaults.textButtonColors().containerColor",
            "contentColor = if (isSystemInDarkTheme()) Color(0xFF000000) else ButtonDefaults.textButtonColors().contentColor",
            "contentColor = if (isSystemInDarkTheme()) Color(0xFF000000) else ButtonDefaults.buttonColors().contentColor",
        ] {
            assert!(output.contains(expected), "missing {expected}: {output}");
        }
        assert_eq!(output.matches(".background(").count(), 1);
    }

    #[test]
    fn inset_lists_keep_horizontal_stacks_in_one_padded_row() {
        let output =
            generated("list inset\n  div flex-row items-center\n    span \"A\"\n    span \"B\"");
        assert!(output.contains("Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically)"));
        assert_eq!(output.matches("vertical = 10.dp").count(), 1);
        assert!(!output.contains("HorizontalDivider("));
    }

    #[test]
    fn inset_lists_keep_explicit_column_layout_inside_one_row() {
        for (hint, layout) in [
            ("gap-8", "verticalArrangement = Arrangement.spacedBy(32.dp)"),
            ("items-end", "horizontalAlignment = Alignment.End"),
            (
                "justify-between",
                "verticalArrangement = Arrangement.SpaceBetween",
            ),
        ] {
            let output = generated(&format!(
                "list inset\n  vstack {hint}\n    span \"A\"\n    span \"B\""
            ));
            assert!(output.contains(layout), "{output}");
            assert_eq!(output.matches("vertical = 10.dp").count(), 1);
            assert!(!output.contains("HorizontalDivider("));
        }
    }

    #[test]
    fn hidden_spaced_stack_hides_the_inset_card_but_keeps_its_own_layout() {
        let output = generated(concat!(
            "list inset\n  vstack hidden gap-8 bg-white p-2 @longpress=\"inspect\"\n",
            "    span \"A\"\n    span \"B\""
        ));
        assert!(output.contains(concat!(
            "Column(modifier = Modifier.alpha(0f).clip(RoundedCornerShape(12.dp))",
            ".background(MaterialTheme.colorScheme.surfaceColorAtElevation(3.dp)))"
        )));
        assert!(output.contains(concat!(
            "Column(modifier = Modifier.crepusLongPress(\"inspect\")",
            ".background(Color(0xFFFFFFFF)).padding(8.dp), ",
            "verticalArrangement = Arrangement.spacedBy(32.dp))"
        )));
        assert_eq!(output.matches(".alpha(0f)").count(), 1);
        assert_eq!(output.matches(".crepusLongPress(\"inspect\")").count(), 1);
        assert_eq!(output.matches("vertical = 10.dp").count(), 1);
        assert!(!output.contains("HorizontalDivider("));
    }

    #[test]
    fn non_stack_inset_rows_move_only_visibility_to_the_card() {
        for (tag, content, expected_child) in [
            ("button", "\"Sync\"", "Text(\"Sync\")"),
            (
                "span",
                "bg-white p-2 \"Status\"",
                "Text(\"Status\", modifier = Modifier.background(Color(0xFFFFFFFF)).padding(8.dp))",
            ),
        ] {
            let visible = generated(&format!("list inset\n  {tag} {content}"));
            let hidden = generated(&format!("list inset\n  {tag} hidden {content}"));
            assert!(visible.contains(expected_child), "{visible}");
            assert!(!visible.contains(".alpha(0f)"));
            assert!(hidden.contains(concat!(
                "Column(modifier = Modifier.alpha(0f).clip(RoundedCornerShape(12.dp))",
                ".background(MaterialTheme.colorScheme.surfaceColorAtElevation(3.dp)))"
            )));
            assert_eq!(hidden.replacen(".alpha(0f)", "", 1), visible);
        }
    }

    #[test]
    fn inset_padding_and_dividers_follow_visible_rows_across_branches_and_loops() {
        let output = generated(concat!(
            "list inset\n  if {enabled}\n    section\n",
            "      if {show}\n        span \"Optional\"\n",
            "      for entry in {items}\n        if {entry.visible}\n          span \"{entry.label}\"\n",
            "        else\n          span \"Fallback\"\n",
            "      span \"After\""
        ));
        let lines = output.lines().map(str::trim).collect::<Vec<_>>().join("\n");
        assert!(lines.contains("if (CrepusStateStore.bool(\"enabled\")) {\nitem {"));
        assert!(lines.contains("var __crepusHasRow = false\nif (CrepusStateStore.bool(\"show\")) {\nif (__crepusHasRow)"));
        assert!(
            lines.contains("if (CrepusStateStore.bool(\"entry.visible\", scopeName = \"entry\"")
        );
        assert!(lines.contains("} else {\nif (__crepusHasRow)"));
        assert_eq!(lines.matches("var __crepusHasRow = false").count(), 1);
        assert_eq!(lines.matches("HorizontalDivider(").count(), 4);
        assert_eq!(lines.matches(concat!(
            "if (__crepusHasRow) HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)\n",
            "__crepusHasRow = true\nColumn(modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp))"
        )).count(), 4, "{lines}");
    }

    #[test]
    fn inset_cards_retain_group_styles_and_scoped_gestures_below_the_header() {
        let output = generated(concat!(
            "list inset\n  for group in {groups}\n",
            "    section header={group.title} text-red-500 dark:bg-black rounded-lg m-1 p-2 @longpress=\"inspect:{group.id}\"\n",
            "      span \"One\"\n      span \"Two\""
        ));
        let (_, card) = output
            .split_once("Text(CrepusStateStore.text(\"group.title\"")
            .unwrap();
        assert!(
            card.contains("CompositionLocalProvider(LocalContentColor provides Color(0xFFFB2C36))")
        );
        assert!(card.contains("Column(modifier = Modifier.crepusLongPress(\"inspect:\" + CrepusStateStore.text(\"group.id\", scopeName = \"group\""));
        assert!(card.contains(concat!(
            ".padding(4.dp).clip(RoundedCornerShape(8.dp)).background(if (isSystemInDarkTheme()) ",
            "Color(0xFF000000) else MaterialTheme.colorScheme.surfaceColorAtElevation(3.dp)).padding(8.dp)"
        )));
        assert_eq!(card.matches("HorizontalDivider(").count(), 1);
    }
}

#[cfg(test)]
mod dynamic_url_tests {
    use super::*;
    #[test]
    fn links_and_image_placeholders_use_scoped_model_reads() {
        let scopes = [ScopeBinding {
            name: "row".into(),
            variable: "rowValue".into(),
        }];
        for node in [
            ViewNode::Image {
                src: "snapshot.png".into(),
                src_bind: Some("row.url".into()),
                alt: None,
                placeholder: None,
                on_long_press: None,
                style: None,
            },
            ViewNode::Link {
                href: "snapshot.html".into(),
                href_bind: Some("row.url".into()),
                target: None,
                rel: None,
                style: None,
                children: vec![],
            },
        ] {
            let output = compose_node(&node, 0, &scopes);
            assert!(
                output.contains(".text(\"row.url\"") && output.contains("rowValue"),
                "{output}"
            );
            assert!(!output.contains("snapshot."), "{output}");
        }
        let node = ViewNode::Link {
            href: String::new(),
            href_bind: Some("url".into()),
            target: None,
            rel: None,
            style: None,
            children: vec![],
        };
        let output = compose_node(&node, 0, &[]);
        assert!(output.contains(".text(\"url\""), "{output}");
        assert!(
            output.contains("isNotEmpty") || output.contains("!crepusHref.isEmpty"),
            "{output}"
        );
    }
}
