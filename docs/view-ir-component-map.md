# View IR component map

**Also:** [View IR contract](view-ir-contract.md) · [Native shells](native.md) · [DSL](dsl.md)

This page states what each View IR node and each common style becomes in SwiftUI and in
Jetpack Compose. `crepuscularity-native` lowers a `.crepus` template to View IR, and
`crepus native codegen` turns that IR into a view for one of the two phones:

```bash
crepus native codegen views/screen.crepus --platform swiftui --out Generated --view-name ScreenView
crepus native codegen views/screen.crepus --platform compose --out android/app/src/main/java/app/generated --view-name ScreenView
```

Both generators are tested against the same templates in
[`crates/crepuscularity-native/tests/native_codegen_map.rs`](../crates/crepuscularity-native/tests/native_codegen_map.rs).
When a mapping changes, change that test with it.

## How a generated screen gets its data and handles a tap

Every generated screen reads from one **store** and reports every action to one **handler**.

| Need | SwiftUI | Compose |
| --- | --- | --- |
| Read text | `CrepusActions.model.text("title")` | `CrepusStateStore.text("title")` |
| Read a flag or a number | `model.bool("linkOk")`, `model.number("quota")` | `CrepusStateStore.bool(...)`, `.number(...)` |
| Read a list | `model.items("items")` | `CrepusStateStore.items("items")` |
| Read a field of the loop item | `model.text("item.label", scopeName: "item", scope: item)` | `CrepusStateStore.text("item.label", scopeName = "item", scope = item)` |
| Send an action | `CrepusActions.perform("choose:" + model.text("item.id", ...))` | `CrepusActions.perform("choose:" + CrepusStateStore.text("item.id", ...))` |
| Edit a bound value | `CrepusActions.performChange(action, bind:, value:)` | `CrepusActions.performChange(action, bind, value)` |

- **Paths.** A binding is a dotted path. Inside a loop, a path that starts with the item's
  name is read from that item; every other path is read from the document.
- **Taps.** A handler is text with paths in braces. The generators substitute each
  `{path}` with a model read, so a tap in a loop sends `choose:0`.
- **Expressions.** A condition such as `{count > 3}` needs a store that evaluates
  expressions. The scaffold's store calls a Rust library through `CrepusRustActions`.
- **No Rust library.** A screen that names only paths runs with a store that walks a JSON
  document. Such a store is about sixty lines on each platform.

## Node kinds

| Node | Template | SwiftUI | Compose |
| --- | --- | --- | --- |
| `text` | `span "Hello {name}"` | `Text` with font, weight, colour and alignment | `Text` with the same arguments |
| `if` | `if {open}` … `else` | `if model.bool("open") { } else { }` | `if (CrepusStateStore.bool("open")) { } else { }` |
| `forEach` | `for item in {items}` | `ForEach` over `model.items("items")` | `forEachIndexed` over `CrepusStateStore.items("items")` |
| `stack` | `vstack gap-2`, `hstack items-center`, `div flex` | `VStack` or `HStack`, or `LazyVGrid` when the row wraps | `Column`, `Row`, or `FlowRow` when the row wraps |
| `stack` with a header | `section header="Sent to Rover"` | The title above the stack. Inside a list: `Section { } header: { Text }` | The title above the stack. Inside an inset list: the title above a card of rows |
| `button` | `button @click="save" "Save"` | `Button` | `TextButton`, or `Button` when the template gives a background |
| `button` with content | `button` holding an `hstack` | The content is the button's label view | The content is drawn inside the button and spans its width |
| `toggle`, `checkbox` | `toggle bind=on` | `Toggle` | `Row` of a label and a `Switch` |
| `slider` | `slider bind=quota min=0 max=100` | `Slider` | `Slider` |
| `progress`, `meter` | `progress value=62 max=100` | `ProgressView` | `LinearProgressIndicator` |
| `badge` | `badge tone="success"` | `Text` | `Text` |
| `divider` | `divider` | `Divider` | `HorizontalDivider` |
| `spacer` | `spacer`, `spacer size=16` | `Spacer()`, `Spacer(minLength: 16)` | In a row or column: the free space along the axis. Otherwise a fixed height |
| `image` | `img src="…" alt="…"` | `Text` with the alt text | `Text` with the alt text |
| `link` | `a href="…"` | `Link` | `clickable` that opens the address |
| `webView` | `iframe src="…"` | `CrepusWebView` (WKWebView) | `AndroidView` (WebView) |
| `scroll` | `scroll axis="row"`, `div overflow-x-auto` | `ScrollView` along the axis | `horizontalScroll` or `verticalScroll` |
| `list` | `list`, `ul` | `List` | `LazyColumn` |
| `list` with `inset` | `list inset` | `.listStyle(.inset)` | 16dp side insets; each group is a rounded card of rows with hairlines |
| `listItem` | `li` | A `VStack` row | A `Column` row |
| `input` | `input bind=note placeholder="Search"` | `TextField`, `SecureField`, or `TextEditor` | `TextField` |
| `picker` | `picker bind=mode` | Segmented `Picker` | `FilterChip` for each option |
| `tabs` | `tabs bind=tab` | `TabView` | `NavigationBar` with one panel shown at a time |
| `dropzone` | `dropzone @drop="import"` | A frame with its children | A frame with its children |
| `filePicker` | `file-picker @pick="choose"` | A button that sends the action | A button that sends the action |
| `slotRotate` | `slot-rotate interval={3200}` | `Text` with the first phrase | `Text` with the first phrase |

## Styles and layout

| Class | View IR | SwiftUI | Compose |
| --- | --- | --- | --- |
| `text-sm`, `font-semibold` | `fontSize`, `fontWeight` | `.font(.system(size:))`, `.fontWeight()` | `fontSize`, `fontWeight` |
| `text-zinc-600`, `bg-white` | `foregroundColor`, `backgroundColor` | `.foregroundStyle`, `.background` | `color`, `.background` |
| `dark:text-zinc-400`, `dark:bg-zinc-900` | `foregroundColorDark`, `backgroundColorDark` | `crepusColor(light, dark)`, a colour that follows the appearance | `crepusColor(light, dark)`, which reads `isSystemInDarkTheme()` |
| `p-4`, `px-2`, `pt-1` and `m-*` | `padding*`, `margin*` | `.padding`, `.padding(.horizontal)` | `.padding` |
| `w-full`, `h-64`, `min-w-*`, `max-h-*` | `width`, `height`, `min*`, `max*` | `.frame` | `.fillMaxWidth`, `.width`, `.heightIn` |
| `rounded-xl` | `cornerRadius` | `.clipShape(RoundedRectangle)` | `.clip(RoundedCornerShape)` |
| `border`, `border-2`, `border-zinc-300` | `borderWidth`, `borderColor` | `.border` | `.border` |
| `gap-3` | `spacing` on the stack | `spacing:` argument | `Arrangement.spacedBy` |
| `items-center`, `items-end` | `alignItems` on the stack | `alignment:` argument | `verticalAlignment` or `horizontalAlignment` |
| `justify-between`, `justify-center` | `justifyContent` on the stack | Spacers or a frame alignment | `Arrangement.SpaceBetween` or an aligned arrangement |
| `flex-wrap` | `flexWrap` on the stack | `LazyVGrid` | `FlowRow` |
| `text-center`, `italic`, `underline`, `line-clamp-2` | `textAlign`, `italic`, `underline`, `lineClamp` | SwiftUI text modifiers | Compose text arguments |

Other `dark:` variants, breakpoints such as `sm:`, and the `hover:`, `focus:` and `active:`
variants set nothing in the IR.

## What `.crepus` covers on each target today

| Target | HTML elements | Styles | Layout |
| --- | --- | --- | --- |
| Web (`crepus web build`) | Every tag is written as the HTML tag of the same name | Classes pass to the bundled UnoCSS runtime, which makes the CSS. Raw CSS in the file is kept | What UnoCSS makes of the classes, including grid and `dark:` variants by a media query |
| GPUI (Rover's pins: `crepuscularity-gpui` 0.5.8, runtime 0.4.18) | Elements are stacks; a text tag is a text run | Palette colours and opacity, type sizes and weights, borders and corners, spacing and sizing | Flex with gap, wrap and alignment, grid columns and rows, absolute and relative position |
| SwiftUI (`aurorality swiftgen` 0.1.0) | `vstack`, `hstack`, `section`, `list`, `item`, `spacer`, `divider`, `scrollview`, `button` | Font sizes, weights, a few zinc colours, padding and gap | Stacks, lists with inset style, section headers |
| SwiftUI (the generator on this branch) | Every node in the table above | Every style in the table above, with dark colours | Stacks, grids that wrap, lists with groups and headers, scrolling along one axis |
| Compose (the generator on this branch) | Every node in the table above | Every style in the table above, with dark colours | The same, with rows in rounded cards for an inset list |
| Compose (Rover's driver before this branch) | `list`, `stack`, `text`, `forEach` and `button` only | Width, corner radius, background and text colour, font size and weight, alignment, padding | Stacks and plain rows; any other node stops the app |

**Not verified:** the web and GPUI rows come from reading the renderers' source, not from
running them. The GPUI list is the class table of `styler.rs` in the pinned runtime.

## Common gaps

- **Images show no pixels.** Both generators draw the alt text.
- **Badges, drop zones and rotating slots are plain.** A badge is text without its tone, a
  drop zone does not take a drop, and a slot shows its first phrase only.
- **Pickers and tabs look different on the two phones.** Segmented against chips, and a
  tab bar against a bottom bar.
- **The native tags are unknown to the web and GPUI targets.** `vstack`, `hstack`, `section`
  with a `header`, `list inset` and `spacer` are ordinary elements there, so they do not
  draw the same screen.
- **GPUI does not scroll.** The pinned styler accepts a scroll or overflow class and draws
  nothing for it, and it ignores `dark:` variants.
- **Grid, shadows and transforms stop at the IR.** The IR carries the hints; the two
  generators read some of them and not others.

## What full coverage takes

1. A role on each stack, so the web and GPUI targets can tell a section, a row and a
   column stack apart, and draw each one as the phones do.
2. Image loading on both phones, a badge with a tone, a slot that changes on a timer, and
   platform pickers behind the drop zone and the file picker.
3. The rest of the style hints in both generators: grid, shadows, transforms and overflow.
4. An expression evaluator in the store, so `if {count > 3}` works without a Rust library.
5. Theme-aware colours on GPUI, so a `dark:` colour follows the system appearance there.
