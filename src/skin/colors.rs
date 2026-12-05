pub type Rgb = [u8; 3];
pub type VisColors = [Rgb; 24];

/// A palette that suits nothing in particular, for skins without one.
pub const DEFAULT_VIS_COLORS: VisColors = [
    [0, 0, 0],
    [24, 33, 41],
    [239, 49, 16],
    [206, 41, 16],
    [214, 90, 0],
    [214, 102, 0],
    [214, 115, 0],
    [198, 123, 8],
    [222, 165, 24],
    [214, 181, 33],
    [189, 222, 41],
    [148, 222, 33],
    [41, 206, 16],
    [50, 190, 16],
    [57, 181, 16],
    [49, 156, 8],
    [41, 148, 0],
    [24, 132, 8],
    [255, 255, 255],
    [214, 214, 222],
    [181, 189, 189],
    [160, 170, 175],
    [148, 156, 165],
    [150, 150, 150],
];

/// Reads `viscolor.txt`: one `r,g,b` per line, in order. Missing lines keep
/// the default colour at that position.
pub fn parse_vis_colors(text: &str) -> VisColors {
    let mut colors = DEFAULT_VIS_COLORS;
    let parsed = text.lines().filter_map(rgb_line).take(colors.len());
    for (slot, color) in colors.iter_mut().zip(parsed) {
        *slot = color;
    }
    colors
}

/// The leading `r,g,b` of a line, ignoring whatever follows it.
fn rgb_line(line: &str) -> Option<Rgb> {
    let mut channels = line
        .split(',')
        .map(str::trim)
        .map(|field| {
            field
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .unwrap_or("")
        })
        .map(|digits| digits.parse::<u32>().ok().map(|value| value.min(255) as u8));
    Some([channels.next()??, channels.next()??, channels.next()??])
}

