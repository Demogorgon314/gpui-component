mod area_chart;
mod bar_chart;
mod candlestick_chart;
mod line_chart;
mod pie_chart;
mod radar_chart;
mod sankey_chart;

pub use area_chart::AreaChart;
pub use bar_chart::BarChart;
pub use candlestick_chart::CandlestickChart;
pub use line_chart::LineChart;
pub use pie_chart::PieChart;
pub use radar_chart::{RadarChart, RadarLabel};
pub use sankey_chart::{SankeyChart, SankeyLabel};

use gpui::{Hsla, SharedString, TextAlign};

use crate::plot::{
    AxisText,
    scale::{Scale, ScaleBand, ScalePoint},
};

/// Build x-axis labels for point-based scales (`LineChart`, `AreaChart`).
///
/// Point scales place items at evenly spaced positions. The first and last
/// labels are always retained and aligned to their respective edges; labels
/// selected by `tick_margin` between them are centered.
pub(crate) fn build_point_x_labels<T, X>(
    data: &[T],
    x_fn: &dyn Fn(&T) -> X,
    x_scale: &ScalePoint<X>,
    tick_margin: usize,
    color: Hsla,
) -> Vec<AxisText>
where
    X: PartialEq + Into<SharedString>,
{
    let data_len = data.len();
    let tick_margin = tick_margin.max(1);
    data.iter()
        .enumerate()
        .filter_map(|(i, d)| {
            let is_endpoint = i == 0 || i + 1 == data_len;
            if !is_endpoint && (i + 1) % tick_margin != 0 {
                return None;
            }
            x_scale.tick(&x_fn(d)).map(|x_tick| {
                let align = match i {
                    0 if data_len == 1 => TextAlign::Center,
                    0 => TextAlign::Left,
                    i if i == data_len - 1 => TextAlign::Right,
                    _ => TextAlign::Center,
                };
                // Call x_fn again to get an owned value for the label text.
                AxisText::new(x_fn(d).into(), x_tick, color).align(align)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use gpui::Hsla;

    use crate::plot::scale::ScalePoint;

    use super::build_point_x_labels;

    fn point_labels(point_count: usize) -> Vec<String> {
        let data = (0..point_count)
            .map(|index| {
                if index + 1 == point_count {
                    "now".to_string()
                } else {
                    format!("-{index}s")
                }
            })
            .collect::<Vec<_>>();
        let scale = ScalePoint::new(data.clone(), vec![0., 100.]);
        build_point_x_labels(
            &data,
            &|label| label.clone(),
            &scale,
            (point_count / 6).max(1),
            Hsla::default(),
        )
        .into_iter()
        .map(|label| label.text.to_string())
        .collect()
    }

    #[test]
    fn point_labels_keep_now_for_non_divisible_sample_counts() {
        for point_count in [13, 121] {
            let labels = point_labels(point_count);
            assert_eq!(labels.first().map(String::as_str), Some("-0s"));
            assert_eq!(labels.last().map(String::as_str), Some("now"));
        }
    }
}

/// Build axis labels for band-based scales (`BarChart`, `CandlestickChart`).
///
/// Band scales place items in evenly sized bands. The returned `tick`
/// coordinate is the centre of each band along the band axis; the caller
/// decides whether to feed the result to `PlotAxis::x_label` (vertical
/// charts) or `PlotAxis::y_label` (horizontal charts).
pub(crate) fn build_band_labels<T, X>(
    data: &[T],
    x_fn: &dyn Fn(&T) -> X,
    x_scale: &ScaleBand<X>,
    band_width: f32,
    tick_margin: usize,
    color: Hsla,
) -> Vec<AxisText>
where
    X: PartialEq + Into<SharedString>,
{
    data.iter()
        .enumerate()
        .filter_map(|(i, d)| {
            if (i + 1) % tick_margin != 0 {
                return None;
            }
            x_scale.tick(&x_fn(d)).map(|x_tick| {
                // Call x_fn again to get an owned value for the label text.
                AxisText::new(x_fn(d).into(), x_tick + band_width / 2., color)
                    .align(TextAlign::Center)
            })
        })
        .collect()
}
