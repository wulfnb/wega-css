# wega-css

CSS parsing, selectors, values, CSSOM and cascade for the Wega browser. One of the module repositories joined by [wega](https://github.com/wulfnb/wega).

| Crate | Path | Purpose |
|---|---|---|
| `wega-css-cache` | `css/cache` | Selector map: candidate rules for an element by id, class and tag |
| `wega-css-calc` | `css/calc` | CSS math functions (calc(), min(), round(), …) as the CSSOM serializes them, ported from Stylo |
| `wega-css-color` | `css/color` | CSS <color> values as the CSSOM serializes them, ported from Stylo |
| `wega-css-cssom` | `css/cssom` | The CSSOM rule tree: rules with cssText serialized as Stylo serializes it, insertRule and deleteRule |
| `wega-css-invalidation` | `css/invalidation` | Which elements a DOM change can restyle, from what the selectors depend on |
| `wega-css-layout-values` | `css/layout-values` | CSS layout values (display, alignment, grid, positions, transforms) as the CSSOM serializes them, ported from Stylo |
| `wega-css-native-values` | `css/native-values` | Native CSSOM property values: longhand dispatch to the ported value parsers and native shorthands, with a fallback value engine |
| `wega-css-parser` | `css/parser` | CSS stylesheet, at-rule, media query and declaration parsing |
| `wega-css-queries` | `css/queries` | Media query lists and container conditions as the CSSOM serializes them, ported from Stylo |
| `wega-css-selectors` | `css/selectors` | CSS selector parsing, specificity and matching |
| `wega-css-shapes` | `css/shapes` | CSS shape values (clip-path, offset-path, d) as the CSSOM serializes them, ported from Stylo |
| `wega-css-specified` | `css/specified` | CSS specified values as the CSSOM serializes them, ported from Stylo |
| `wega-style` | `css/style-engine` | CSS cascade, user-agent sheet, presentational hints and computed styles |
| `wega-css-supports` | `css/supports` | Supports conditions (CSS.supports(), @supports) evaluated as Stylo evaluates them |
| `wega-css-syntax` | `css/syntax` | Shared result type and token helpers for Wega's CSSOM value parsers |
| `wega-css-values` | `css/values` | CSS value types: lengths, math functions, colors, gradients, transforms, shadows, grid tracks |

Depends on: [wega-dom](https://github.com/wulfnb/wega-dom).

## Develop

    cargo test --workspace --all-features -- --test-threads=1
    cargo clippy --workspace --all-targets --all-features -- -D warnings

To build the browser against a local checkout of this repository, use
`scripts/local-modules.py` in `wega`.

## Release

1. Merge to `main` and wait for CI. Tag only a commit whose "Wega with this change" job passed:
   it builds the browser with this repository's commit and runs the engine suite on Linux.
2. Tag the commit: `git tag vX.Y.Z && git push origin vX.Y.Z`. Never move a published tag.
3. Update the repositories that depend on it, in order, then `wega` with `scripts/bump-module.py`.

Every repository in one build must use the same tag of this one; two tags give two
incompatible copies of each type.
