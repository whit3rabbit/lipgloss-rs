use lipgloss::{thick_border, width, Style};
use lipgloss_table::Table;

fn sample() -> Table {
    Table::new()
        .headers(["NAME", "JAPANESE", "OFFICIAL ROM."])
        .row(["Charmander", "ヒトカゲ", "Hitokage"])
        .row(["Squirtle", "ゼニガメ", "Zenigame"])
        .style_func(|_, _| Style::new().padding(0, 1, 0, 1))
        .border(thick_border())
}

fn assert_grid(output: &str, columns: usize) {
    let mut expected = None;
    for line in output.lines() {
        assert_eq!(width(line), columns, "{output}");
        let borders: Vec<_> = line
            .match_indices(['┃', '┏', '┳', '┓', '┣', '╋', '┫', '┗', '┻', '┛'])
            .map(|(i, _)| width(&line[..i]))
            .collect();
        assert_eq!(borders.len(), 4, "{output}");
        assert_eq!(
            expected.get_or_insert_with(|| borders.clone()),
            &borders,
            "{output}"
        );
    }
}

#[test]
fn wrapped_cells_share_physical_lines() {
    for columns in 18..=48 {
        let mut table = sample().width(columns);
        let output = table.render();
        assert_grid(&output, columns as usize);
        assert_eq!(table.compute_height(), output.lines().count(), "{output}");
        assert_eq!(output.matches('ゲ').count(), 1);
    }
}

#[test]
fn truncation_reserves_padding() {
    let mut table = sample().width(24).wrap(false);
    let output = table.render();
    assert_grid(&output, 24);
    assert_eq!(output.lines().count(), 6, "{output}");
    assert!(output.contains('…'));
}

#[test]
fn wrapped_rows_respect_height() {
    let output = sample().width(24).height(7).render();
    assert_grid(&output, 24);
    assert!(output.lines().count() <= 7, "{output}");
    assert!(output.contains('…'));
}

#[test]
fn sparse_column_keeps_room_for_wide_text() {
    let mut table = Table::new()
        .headers(["NAME", "TYPE 2", "LOCATION"])
        .rows([
            ["Bulbasaur", "東京", "Vermilion"],
            ["Squirtle", "", "Pallet"],
            ["Venusaur", "", "Cerulean"],
            ["Charizard", "", "Pewter"],
            ["Charmeleon", "", "Viridian"],
        ])
        .border(thick_border())
        .style_func(|_, _| Style::new().padding(0, 1, 0, 1))
        .width(22);
    let output = table.render();
    assert_grid(&output, 22);
    assert!(output.contains('東') && output.contains('京'), "{output}");
}

#[test]
fn border_column_disabled_keeps_exact_width() {
    let mut table = sample().border_column(false).width(30);
    let output = table.render();
    for line in output.lines() {
        assert_eq!(width(line), 30, "{output}");
    }
}

#[test]
fn outer_borders_disabled_keeps_exact_width() {
    let mut table = sample().border_left(false).border_right(false).width(28);
    let output = table.render();
    for line in output.lines() {
        assert_eq!(width(line), 28, "{output}");
    }
}

#[test]
fn border_style_applies_to_vertical_and_overflow_borders() {
    use lipgloss::{renderer, Color};
    renderer::set_color_profile(renderer::ColorProfileKind::TrueColor);
    let mut table = sample()
        .border_style(Style::new().foreground(Color::from("#FF00AA")))
        .width(24)
        .height(7);
    let output = table.render();
    let lines: Vec<&str> = output.lines().collect();
    assert!(lines.len() <= 7, "{output}");
    // Data row and overflow row lines should carry the border ANSI color sequence.
    assert!(
        lines.iter().any(|l| l.contains('┃') && l.contains("\x1b[")),
        "expected styled vertical border: {output:?}"
    );
    assert!(
        lines.iter().any(|l| l.contains('…') && l.contains("\x1b[")),
        "expected styled overflow row border: {output:?}"
    );
}

#[test]
fn display_preserves_boxed_style_func() {
    use lipgloss::{renderer, Color};
    renderer::set_color_profile(renderer::ColorProfileKind::TrueColor);
    let accent = Color::from("#00FF88");
    let mut table = Table::new()
        .headers(["Key", "Val"])
        .row(["a", "1"])
        .style_func_boxed(move |row, _| {
            if row == 0 {
                Style::new().foreground(accent.clone())
            } else {
                Style::new()
            }
        });
    assert_eq!(table.to_string(), table.render());
}

#[test]
fn wrapped_row_preserves_background_on_shorter_cells() {
    use lipgloss::{renderer, Color};
    renderer::set_color_profile(renderer::ColorProfileKind::TrueColor);
    let mut table = Table::new()
        .headers(["Col1", "Col2"])
        .row(["hi", "wordone wordtwo wordthree wordfour"])
        .border(thick_border())
        .style_func(|row, _| {
            if row == 0 {
                Style::new()
                    .background(Color::from("#00432F"))
                    .padding(0, 1, 0, 1)
            } else {
                Style::new().padding(0, 1, 0, 1)
            }
        })
        .width(24);
    let output = table.render();
    let data_lines: Vec<&str> = output
        .lines()
        .filter(|l| l.contains('┃') && !l.contains("Col1"))
        .collect();
    assert!(data_lines.len() >= 2, "expected wrapped row: {output}");
    for line in data_lines {
        assert_eq!(width(line), 24, "{line}");
        // First cell (even on continuation lines) must keep background styling.
        assert!(
            line.contains("\x1b[48;2;0;67;47m"),
            "missing background style on line: {line:?}"
        );
    }
}

#[test]
fn all_fixed_columns_do_not_panic_or_expand() {
    let mut table = Table::new()
        .headers(["A", "B"])
        .row(["1", "2"])
        .style_func(|_, _| Style::new().width(5))
        .width(40);
    let output = table.render();
    assert!(!output.is_empty());
    // 2 cols * 5 + 3 vertical borders = 13
    for line in output.lines() {
        assert_eq!(width(line), 13, "{output}");
    }
}

#[test]
fn wide_glyph_in_single_cell_column_preserves_grid() {
    let mut table = Table::new()
        .headers(["A", "B"])
        .row(["東京", "x"])
        .border(thick_border())
        .width(5); // 3 borders + 2 1-cell columns
    let output = table.render();
    for line in output.lines() {
        assert_eq!(width(line), 5, "{output}");
    }
}
