pub(super) fn draw(dir: &std::path::Path) {
    for change in ["Wind", "Waves", "Visibility"] {
        for style in ["before", "Line", "Bars", "Area", "Dots"] {
            let chart = image::RgbImage::from_fn(600, 252, |x, y| {
                let height = |n: u32| match change {
                    "Wind" => 42_u32.saturating_add(n.abs_diff(7).saturating_mul(19)),
                    "Waves" => 70_u32.saturating_add(n.abs_diff(4).saturating_mul(13)),
                    _ => 182_u32.saturating_sub(n.abs_diff(6).saturating_mul(24)),
                };
                let n = x / 46;
                let mid = x % 46;
                let a = height(x.saturating_sub(23) / 46);
                let b = height((x.saturating_sub(23) / 46).saturating_add(1));
                let offset = x.saturating_sub(23) % 46;
                let line = a
                    .saturating_mul(46_u32.saturating_sub(offset))
                    .saturating_add(b.saturating_mul(offset))
                    / 46;
                let color = match style {
                    "Bars" if y >= height(n) && y < 222 && (6..40).contains(&mid) => {
                        [148, 226, 213]
                    }
                    "Dots" if mid.abs_diff(23) < 8 && y.abs_diff(height(n)) < 8 => [249, 226, 175],
                    "Area" if y >= line && y < 222 => [183, 121, 110],
                    "Line" if y.abs_diff(line) < 4 => [137, 180, 250],
                    "before" if y.abs_diff(line) < 3 => [166, 173, 200],
                    _ if y % 54 < 2 => [63, 63, 78],
                    _ => [22, 22, 33],
                };
                image::Rgb(color)
            });
            if style == "before" {
                for option in ["Line", "Bars", "Area"] {
                    chart
                        .save(dir.join(format!("{change}-{option}-before.png")))
                        .unwrap();
                }
            } else {
                chart
                    .save(dir.join(format!("{change}-{style}-after.png")))
                    .unwrap();
            }
        }
    }
}
