//! Copying one computed property between styles, for `inherit` and `initial`.
//!
//! Reference (concepts, not code): Stylo `properties/cascade.rs`.
use crate::*;
use wega_css_parser::shorthand_properties;
use wega_css_values::*;

/// Copies `prop` from `source`; `false` for a property this does not know. Shorthands copy
/// all their longhands, flow-relative properties the side they stand for.
pub(crate) fn copy_property(
    target: &mut ComputedStyle,
    source: &ComputedStyle,
    prop: &str,
) -> bool {
    if let Some(physical) = logical_single(prop) {
        let physical = flow_relative(physical, target.writing_mode, target.direction_rtl);
        return copy_property(target, source, &physical);
    }
    if let Some((start, end, _)) = logical_longhands(prop) {
        return [start, end].into_iter().all(|side| {
            let physical = flow_relative(side, target.writing_mode, target.direction_rtl);
            copy_property(target, source, &physical)
        });
    }
    let parts: &[&str] = match prop {
        "inset" => &["top", "right", "bottom", "left"],
        "overflow" => &["overflow-x", "overflow-y"],
        "gap" | "grid-gap" => &["row-gap", "column-gap"],
        "background" => &[
            "background-color",
            "background-image",
            "background-position",
            "background-size",
            "background-repeat",
            "background-clip",
        ],
        "mask" | "-webkit-mask" => &["mask-image", "mask-size", "mask-position", "mask-repeat"],
        "grid-area" => &["grid-row", "grid-column"],
        "grid-template" => &[
            "grid-template-rows",
            "grid-template-columns",
            "grid-template-areas",
        ],
        "grid" => &[
            "grid-template",
            "grid-auto-rows",
            "grid-auto-columns",
            "grid-auto-flow",
        ],
        _ => shorthand_properties(prop),
    };
    if !parts.is_empty() {
        return parts.iter().all(|part| copy_property(target, source, part));
    }
    if copy_side(target, source, prop) {
        return true;
    }
    match prop {
        "flex-wrap" => {
            target.flex_wrap = source.flex_wrap;
            target.flex_wrap_reverse = source.flex_wrap_reverse;
            target.flex_balance = source.flex_balance;
            return true;
        }
        "background-image" => {
            target.background_image = source.background_image.clone();
            target.background_gradient = source.background_gradient.clone();
            return true;
        }
        "row-gap" => {
            target.row_gap = source.row_gap;
            target.row_gap_percent = source.row_gap_percent;
            return true;
        }
        "column-gap" | "grid-column-gap" => {
            target.column_gap = source.column_gap;
            target.column_gap_percent = source.column_gap_percent;
            return true;
        }
        "line-height" => {
            target.line_height = source.line_height;
            target.line_height_factor = source.line_height_factor;
            target.line_height_normal = source.line_height_normal;
            return true;
        }
        "width" => target.width_of_content = source.width_of_content,
        "visibility" => target.visibility_collapse = source.visibility_collapse,
        "text-wrap-mode" => {
            target.white_space = target.white_space.wrapping(!matches!(
                source.white_space,
                WhiteSpace::NoWrap | WhiteSpace::Pre
            ));
            return true;
        }
        _ => {}
    }
    if prop == "background-color" {
        target.background_color_current = source.background_color_current.clone();
        // A currentcolor-relative value resolves against the inheriting element's color.
        if let Some(declared) = &source.background_color_current
            && let Some(color) = Color::parse(&resolve_current_color(declared, target.color))
        {
            target.background_color = color;
            return true;
        }
    }
    macro_rules! copy { ($($name:literal => $field:ident),* $(,)?) => { match prop { $( $name => target.$field=source.$field.clone(), )* _=>return false } } }
    copy! { "display"=>display,"position"=>position,"box-sizing"=>box_sizing,"aspect-ratio"=>aspect_ratio,
    "color"=>color,"background-color"=>background_color,"background-position"=>background_position,
    "background-size"=>background_size,"background-repeat"=>background_repeat,"background-clip"=>background_clip_text,
    "mask-image"=>mask_image,"mask-size"=>mask_size,"mask-position"=>mask_position,"mask-repeat"=>mask_repeat,
    "-webkit-mask-image"=>mask_image,"-webkit-mask-size"=>mask_size,"-webkit-mask-position"=>mask_position,
    "-webkit-mask-repeat"=>mask_repeat,"clip-path"=>clip_path,"float"=>float,"clear"=>clear,
    "width"=>width,"height"=>height,"min-width"=>min_width,"max-width"=>max_width,"min-height"=>min_height,"max-height"=>max_height,
    "margin"=>margin,"padding"=>padding,"font-size"=>font_size,"font-family"=>font_family,
    "letter-spacing"=>letter_spacing,"font-size-adjust"=>font_size_adjust,"text-wrap"=>text_balance,"text-wrap-style"=>text_balance,"word-spacing"=>word_spacing,"font-weight"=>font_weight,"font-style"=>font_italic,"white-space"=>white_space,"text-align"=>text_align,
    "opacity"=>opacity,"visibility"=>visible,"border-collapse"=>border_collapse,"border-spacing"=>border_spacing,"caption-side"=>caption_bottom,"empty-cells"=>empty_cells_hide,"table-layout"=>table_fixed,"pointer-events"=>pointer_events,"cursor"=>cursor,"content"=>content,"quotes"=>quotes,"top"=>top,"right"=>right,"bottom"=>bottom,"left"=>left,"z-index"=>z_index,
    "transform"=>transform,"transform-origin"=>transform_origin,"translate"=>translate,"rotate"=>rotate,"scale"=>scale,"box-shadow"=>box_shadow,"filter"=>filter,
    "-webkit-text-fill-color"=>text_fill_color,"border-radius"=>border_radii,
    "overflow-x"=>overflow_x,"overflow-y"=>overflow_y,"flex-direction"=>flex_direction,
    "flex-grow"=>flex_grow,"flex-shrink"=>flex_shrink,"flex-basis"=>flex_basis,"align-items"=>align_items,"align-self"=>align_self,"justify-items"=>justify_items,"justify-self"=>justify_self,"order"=>order,"grid-row"=>grid_row,"grid-column"=>grid_column,"grid-template-columns"=>grid_template_columns,"grid-template-rows"=>grid_template_rows,"grid-template-areas"=>grid_template_areas,"grid-auto-columns"=>grid_auto_columns,"grid-auto-rows"=>grid_auto_rows,"grid-auto-flow"=>grid_auto_flow,"justify-content"=>justify_content,"align-content"=>align_content,"writing-mode"=>writing_mode,"direction"=>direction_rtl,"object-fit"=>object_fit,"object-position"=>object_position,"vertical-align"=>vertical_align }
    let font_size = source.font_size;
    let length = match prop {
        "width" => &mut target.width,
        "height" => &mut target.height,
        "min-width" => &mut target.min_width,
        "max-width" => &mut target.max_width,
        "min-height" => &mut target.min_height,
        "max-height" => &mut target.max_height,
        "top" => &mut target.top,
        "right" => &mut target.right,
        "bottom" => &mut target.bottom,
        "left" => &mut target.left,
        "flex-basis" => &mut target.flex_basis,
        "margin" | "padding" => {
            let edges = match prop {
                "margin" => &mut target.margin,
                _ => &mut target.padding,
            };
            for edge in [
                &mut edges.top,
                &mut edges.right,
                &mut edges.bottom,
                &mut edges.left,
            ] {
                *edge = without_em(*edge, font_size);
            }
            return true;
        }
        _ => return true,
    };
    *length = without_em(*length, font_size);
    true
}

/// `length` with `em` resolved: an inherited length keeps the font size of its own element.
fn without_em(length: Length, font_size: f64) -> Length {
    match length {
        Length::Em(n) => Length::Px(n * font_size),
        Length::Calc([px, percent, em, rem]) => {
            Length::Calc([px + em * font_size, percent, 0.0, rem])
        }
        Length::Clamp(terms) => Length::Clamp(
            terms.map(|[px, percent, em, rem]| [px + em * font_size as f32, percent, 0.0, rem]),
        ),
        _ => length,
    }
}

/// Copies the properties of single sides, corners and grid lines.
fn copy_side(target: &mut ComputedStyle, source: &ComputedStyle, prop: &str) -> bool {
    if let Some(i) = corner(prop) {
        target.border_radii[i] = source.border_radii[i];
        return true;
    }
    match prop {
        "grid-row-start" => target.grid_row.0 = source.grid_row.0.clone(),
        "grid-row-end" => target.grid_row.1 = source.grid_row.1.clone(),
        "grid-column-start" => target.grid_column.0 = source.grid_column.0.clone(),
        "grid-column-end" => target.grid_column.1 = source.grid_column.1.clone(),
        _ => {
            let (group, rest) = prop.split_once('-').unwrap_or((prop, ""));
            if matches!(group, "margin" | "padding") {
                let (to, from) = match group {
                    "margin" => (&mut target.margin, &source.margin),
                    _ => (&mut target.padding, &source.padding),
                };
                let (to, from) = match rest {
                    "top" => (&mut to.top, from.top),
                    "right" => (&mut to.right, from.right),
                    "bottom" => (&mut to.bottom, from.bottom),
                    "left" => (&mut to.left, from.left),
                    _ => return false,
                };
                *to = without_em(from, source.font_size);
                return true;
            }
            if group != "border" {
                return false;
            }
            // `border`, `border-color`, `border-top` or `border-top-color`.
            let (side, part) = rest.split_once('-').unwrap_or((rest, ""));
            let sides = ["top", "right", "bottom", "left"];
            let (only, part) = match sides.iter().position(|s| *s == side) {
                Some(side) => (Some(side), part),
                None => (None, rest),
            };
            if !matches!(part, "" | "width" | "color" | "style") {
                return false;
            }
            let from = [
                &source.borders.top,
                &source.borders.right,
                &source.borders.bottom,
                &source.borders.left,
            ];
            for i in (0..4).filter(|i| only.is_none_or(|only| only == *i)) {
                if matches!(part, "" | "width") {
                    border_side(target, i).width = from[i].width;
                }
                if matches!(part, "" | "color") {
                    border_side(target, i).color = from[i].color;
                }
                if matches!(part, "" | "style") {
                    target.border_styles[i] = source.border_styles[i];
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use wega_css_parser::{properties_table, supported_property};

    #[test]
    fn every_supported_property_can_be_copied() {
        let longhands = properties_table::LONGHANDS.iter().map(|p| p.name);
        let shorthands = properties_table::SHORTHANDS.iter().map(|p| p.name);
        let names: Vec<_> = longhands
            .chain(shorthands)
            .filter(|name| supported_property(name) || logical_single(name).is_some())
            .collect();
        assert!(names.len() > 100, "{}", names.len());
        let source = ComputedStyle::default();
        let missing: Vec<_> = names
            .into_iter()
            .filter(|name| !copy_property(&mut ComputedStyle::default(), &source, name))
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
}
