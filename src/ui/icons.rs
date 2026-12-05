// src/ui/icons.rs
//! Vector-drawn icons (no font glyphs, so nothing renders as tofu boxes).
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Shuffle,
    Prev,
    Play,
    Pause,
    Next,
    Repeat,
    RepeatOne,
    Speaker(u8), // 0 = muted, 1..=3 waves
    Lyrics,
    Queue,
    Star,
    StarFilled,
    Dots,
    Gear,
    Home,
    NewGrid,
    Radio,
    Library,
    Recent,
    Mic,
    Albums,
    Note,
    Playlists,
    AllPlaylists,
    FavBox,
    Close,
    Plus,
    Refresh,
    Folder,
}

fn tri(p: &Painter, c: Pos2, pts: [(f32, f32); 3], col: Color32) {
    p.add(Shape::convex_polygon(
        pts.iter().map(|(x, y)| c + vec2(*x, *y)).collect(),
        col,
        Stroke::NONE,
    ));
}

fn line(p: &Painter, c: Pos2, pts: &[(f32, f32)], w: f32, col: Color32) {
    p.add(Shape::line(
        pts.iter().map(|(x, y)| c + vec2(*x, *y)).collect(),
        Stroke::new(w, col),
    ));
}

fn arc(p: &Painter, c: Pos2, r: f32, w: f32, col: Color32) {
    let pts: Vec<Pos2> = (-5..=5)
        .map(|i| {
            let a = (i as f32) * 9.0_f32.to_radians();
            c + vec2(a.cos() * r, a.sin() * r)
        })
        .collect();
    p.add(Shape::line(pts, Stroke::new(w, col)));
}

macro_rules! svg {
    ($name:literal) => {
        (
            concat!("bytes://apple-music-icon-", $name, ".svg"),
            include_bytes!(concat!("../../assets/icons/", $name, ".svg")).as_slice(),
        )
    };
}

/// Lucide SVG (ISC licensed, see assets/icons/LICENSE.txt) standing in for a painted icon.
fn svg_for(icon: Icon) -> Option<(&'static str, &'static [u8], f32)> {
    let (uri, bytes) = match icon {
        Icon::Play => svg!("play-filled"),
        Icon::Pause => svg!("pause-filled"),
        Icon::Shuffle => svg!("shuffle"),
        Icon::Repeat => svg!("repeat"),
        Icon::RepeatOne => svg!("repeat-1"),
        Icon::Speaker(1) => svg!("volume-1"),
        Icon::Speaker(2) | Icon::Speaker(3) => svg!("volume"),
        Icon::Queue => svg!("list-music"),
        Icon::Home => svg!("house"),
        Icon::Radio => svg!("radio"),
        Icon::Library => svg!("library"),
        _ => return None,
    };
    let size = match icon {
        Icon::Play | Icon::Pause => 24.0,
        _ => 20.0,
    };
    Some((uri, bytes, size))
}

/// Draws an SVG icon tinted with `col`; false when it is not ready, so the caller paints the fallback.
fn paint_svg(p: &Painter, icon: Icon, c: Pos2, col: Color32) -> bool {
    let Some((uri, bytes, size)) = svg_for(icon) else { return false };
    let rect = Rect::from_center_size(c, vec2(size, size));
    let img = egui::Image::from_bytes(uri, bytes);
    match img.load_for_size(p.ctx(), rect.size()) {
        Ok(egui::load::TexturePoll::Ready { texture }) => {
            p.image(
                texture.id,
                rect,
                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                col,
            );
            true
        }
        _ => false,
    }
}

/// Paints `icon` centered at `c`; the glyph fits roughly in a 20x20 box.
pub fn paint(p: &Painter, icon: Icon, c: Pos2, col: Color32, bg: Color32) {
    if paint_svg(p, icon, c, col) {
        return;
    }
    paint_vector(p, icon, c, col, bg);
}

fn paint_vector(p: &Painter, icon: Icon, c: Pos2, col: Color32, bg: Color32) {
    match icon {
        Icon::Play => tri(p, c, [(-6.0, -8.0), (-6.0, 8.0), (8.0, 0.0)], col),
        Icon::Pause => {
            p.rect_filled(Rect::from_center_size(c + vec2(-4.0, 0.0), vec2(4.0, 15.0)), CornerRadius::same(1), col);
            p.rect_filled(Rect::from_center_size(c + vec2(4.0, 0.0), vec2(4.0, 15.0)), CornerRadius::same(1), col);
        }
        Icon::Next => {
            tri(p, c, [(-9.0, -6.0), (-9.0, 6.0), (0.0, 0.0)], col);
            tri(p, c, [(0.0, -6.0), (0.0, 6.0), (9.0, 0.0)], col);
        }
        Icon::Prev => {
            tri(p, c, [(9.0, -6.0), (9.0, 6.0), (0.0, 0.0)], col);
            tri(p, c, [(0.0, -6.0), (0.0, 6.0), (-9.0, 0.0)], col);
        }
        Icon::Shuffle => {
            line(p, c, &[(-8.0, -4.5), (-3.0, -4.5), (3.0, 4.5), (6.0, 4.5)], 1.6, col);
            line(p, c, &[(-8.0, 4.5), (-3.0, 4.5), (3.0, -4.5), (6.0, -4.5)], 1.6, col);
            tri(p, c, [(5.0, 1.5), (5.0, 7.5), (9.0, 4.5)], col);
            tri(p, c, [(5.0, -7.5), (5.0, -1.5), (9.0, -4.5)], col);
        }
        Icon::Repeat | Icon::RepeatOne => {
            line(p, c, &[(-8.0, 2.0), (-8.0, -3.5), (3.0, -3.5)], 1.6, col);
            tri(p, c, [(2.0, -7.0), (2.0, 0.0), (7.0, -3.5)], col);
            line(p, c, &[(8.0, -2.0), (8.0, 3.5), (-3.0, 3.5)], 1.6, col);
            tri(p, c, [(-2.0, 0.0), (-2.0, 7.0), (-7.0, 3.5)], col);
            if icon == Icon::RepeatOne {
                p.text(
                    c,
                    egui::Align2::CENTER_CENTER,
                    "1",
                    egui::FontId::proportional(8.0),
                    col,
                );
            }
        }
        Icon::Speaker(level) => {
            p.add(Shape::convex_polygon(
                vec![
                    c + vec2(-9.0, -3.0),
                    c + vec2(-5.0, -3.0),
                    c + vec2(0.0, -7.5),
                    c + vec2(0.0, 7.5),
                    c + vec2(-5.0, 3.0),
                    c + vec2(-9.0, 3.0),
                ],
                col,
                Stroke::NONE,
            ));
            if level == 0 {
                line(p, c, &[(3.5, -3.5), (9.0, 3.5)], 1.6, col);
                line(p, c, &[(9.0, -3.5), (3.5, 3.5)], 1.6, col);
            } else {
                for (i, r) in [4.0_f32, 7.0, 10.0].iter().enumerate() {
                    if (i as u8) < level {
                        arc(p, c + vec2(0.0, 0.0), *r, 1.5, col);
                    }
                }
            }
        }
        Icon::Lyrics => {
            p.rect_filled(
                Rect::from_center_size(c + vec2(0.0, -1.0), vec2(18.0, 15.0)),
                CornerRadius::same(4),
                col,
            );
            tri(p, c, [(-5.0, 5.0), (-5.0, 10.0), (1.0, 5.0)], col);
            for dx in [-3.2_f32, 3.2] {
                p.circle_filled(c + vec2(dx, -2.0), 2.4, bg);
                line(p, c, &[(dx + 1.6, -1.0), (dx + 0.2, 3.0)], 1.4, bg);
            }
        }
        Icon::Queue => {
            for dy in [-5.5_f32, 0.0, 5.5] {
                p.circle_filled(c + vec2(-7.0, dy), 1.5, col);
                p.rect_filled(
                    Rect::from_min_max(c + vec2(-3.5, dy - 1.2), c + vec2(9.0, dy + 1.2)),
                    CornerRadius::same(1),
                    col,
                );
            }
        }
        Icon::Star | Icon::StarFilled => {
            let pts: Vec<Pos2> = (0..10)
                .map(|i| {
                    let r = if i % 2 == 0 { 7.0 } else { 3.0 };
                    let a = (i as f32) * 36.0_f32.to_radians() - std::f32::consts::FRAC_PI_2;
                    c + vec2(a.cos() * r, a.sin() * r)
                })
                .collect();
            if icon == Icon::StarFilled {
                // A star is concave, so fill it as a fan of triangles around the centre.
                let mut mesh = egui::Mesh::default();
                mesh.colored_vertex(c, col);
                for pt in &pts {
                    mesh.colored_vertex(*pt, col);
                }
                let n = pts.len() as u32;
                for i in 0..n {
                    mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
                }
                p.add(Shape::mesh(mesh));
                let mut closed = pts;
                closed.push(closed[0]);
                p.add(Shape::line(closed, Stroke::new(1.2, col)));
            } else {
                let mut closed = pts;
                closed.push(closed[0]);
                p.add(Shape::line(closed, Stroke::new(1.2, col)));
            }
        }
        Icon::Dots => {
            for dx in [-5.0_f32, 0.0, 5.0] {
                p.circle_filled(c + vec2(dx, 0.0), 1.4, col);
            }
        }
        Icon::Home => {
            let st = 1.5;
            line(p, c, &[(-8.0, 0.0), (0.0, -7.5), (8.0, 0.0)], st, col);
            line(p, c, &[(-6.0, -1.5), (-6.0, 7.5), (6.0, 7.5), (6.0, -1.5)], st, col);
            line(p, c, &[(-2.0, 7.5), (-2.0, 3.0), (2.0, 3.0), (2.0, 7.5)], st, col);
        }
        Icon::NewGrid => {
            for (dx, dy) in [(-8.0_f32, -8.0_f32), (1.5, -8.0), (-8.0, 1.5), (1.5, 1.5)] {
                p.rect_stroke(
                    Rect::from_min_size(c + vec2(dx, dy), vec2(6.5, 6.5)),
                    CornerRadius::same(1),
                    Stroke::new(1.4, col),
                    egui::StrokeKind::Inside,
                );
            }
        }
        Icon::Radio => {
            p.circle_filled(c, 2.0, col);
            for r in [5.0_f32, 8.5] {
                for sign in [-1.0_f32, 1.0] {
                    let pts: Vec<Pos2> = (-4..=4)
                        .map(|i| {
                            let a = (i as f32) * 10.0_f32.to_radians();
                            c + vec2(sign * a.cos() * r, a.sin() * r)
                        })
                        .collect();
                    p.add(Shape::line(pts, Stroke::new(1.4, col)));
                }
            }
        }
        Icon::Library => {
            p.rect_stroke(
                Rect::from_min_max(c + vec2(-6.0, -8.0), c + vec2(6.0, 8.0)),
                CornerRadius::same(2),
                Stroke::new(1.5, col),
                egui::StrokeKind::Inside,
            );
            line(p, c, &[(-3.0, -3.0), (3.0, -3.0)], 1.4, col);
            p.circle_filled(c + vec2(-1.0, 3.5), 1.8, col);
            line(p, c, &[(0.8, 3.5), (0.8, -0.5)], 1.4, col);
        }
        Icon::Recent => {
            p.circle_stroke(c, 7.5, Stroke::new(1.5, col));
            line(p, c, &[(0.0, -4.5), (0.0, 0.0), (3.5, 2.0)], 1.4, col);
        }
        Icon::Mic => {
            line(p, c, &[(1.0, -1.0), (5.5, -5.5)], 5.0, col);
            line(p, c, &[(-0.5, 0.5), (-7.0, 7.0)], 1.8, col);
        }
        Icon::Albums => {
            p.rect_stroke(
                Rect::from_min_max(c + vec2(-6.0, -4.0), c + vec2(6.0, 8.0)),
                CornerRadius::same(2),
                Stroke::new(1.5, col),
                egui::StrokeKind::Inside,
            );
            line(p, c, &[(-4.0, -7.0), (4.0, -7.0)], 1.4, col);
            line(p, c, &[(-2.0, -10.0), (2.0, -10.0)], 1.4, col);
        }
        Icon::Note => {
            p.circle_filled(c + vec2(-2.5, 5.0), 3.0, col);
            line(p, c, &[(0.0, 5.0), (0.0, -7.0), (5.0, -4.0)], 1.8, col);
        }
        Icon::Playlists => {
            for dy in [-6.0_f32, -1.0, 4.0] {
                line(p, c, &[(-8.0, dy), (2.0, dy)], 1.6, col);
            }
            p.circle_filled(c + vec2(4.0, 6.0), 2.4, col);
            line(p, c, &[(6.4, 6.0), (6.4, -2.0)], 1.5, col);
        }
        Icon::AllPlaylists => {
            for ix in -1..=1 {
                for iy in -1..=1 {
                    p.rect_filled(
                        Rect::from_center_size(c + vec2(ix as f32 * 5.5, iy as f32 * 5.5), vec2(3.6, 3.6)),
                        CornerRadius::same(1),
                        col,
                    );
                }
            }
        }
        Icon::FavBox => {
            p.rect_stroke(
                Rect::from_center_size(c, vec2(16.0, 16.0)),
                CornerRadius::same(3),
                Stroke::new(1.5, col),
                egui::StrokeKind::Inside,
            );
            paint(p, Icon::StarFilled, c, col, bg);
        }
        Icon::Close => {
            line(p, c, &[(-5.0, -5.0), (5.0, 5.0)], 1.6, col);
            line(p, c, &[(5.0, -5.0), (-5.0, 5.0)], 1.6, col);
        }
        Icon::Plus => {
            line(p, c, &[(-6.0, 0.0), (6.0, 0.0)], 1.8, col);
            line(p, c, &[(0.0, -6.0), (0.0, 6.0)], 1.8, col);
        }
        Icon::Refresh => {
            let pts: Vec<Pos2> = (0..=22)
                .map(|i| {
                    let a = (40.0 + i as f32 * 13.0_f32).to_radians();
                    c + vec2(a.cos() * 6.0, -a.sin() * 6.0)
                })
                .collect();
            let end = *pts.last().unwrap();
            p.add(Shape::line(pts, Stroke::new(1.6, col)));
            p.add(Shape::convex_polygon(
                vec![end + vec2(-4.0, -3.0), end + vec2(3.0, -3.5), end + vec2(1.5, 3.5)],
                col,
                Stroke::NONE,
            ));
        }
        Icon::Folder => {
            let pts = [(-9.0, -5.0), (-3.0, -5.0), (-1.0, -3.0), (9.0, -3.0), (9.0, 7.0), (-9.0, 7.0), (-9.0, -5.0)];
            line(p, c, &pts, 1.5, col);
        }
        Icon::Gear => {
            p.circle_stroke(c, 5.0, Stroke::new(1.5, col));
            for i in 0..8 {
                let a = (i as f32) * 45.0_f32.to_radians();
                let d = vec2(a.cos(), a.sin());
                p.line_segment([c + d * 6.5, c + d * 8.5], Stroke::new(2.2, col));
            }
        }
    }
}

/// Frameless icon button with a hover plate. Returns the interaction response.
pub fn icon_button(
    ui: &mut Ui,
    id: &'static str,
    center: Pos2,
    size: Vec2,
    icon: Icon,
    col: Color32,
    hover_bg: Color32,
    glyph_bg: Color32,
) -> Response {
    let rect = Rect::from_center_size(center, size);
    let resp = ui.interact(rect, ui.id().with(id), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(5), hover_bg);
    }
    paint(ui.painter(), icon, center, col, glyph_bg);
    resp
}

pub fn apple_logo(p: &Painter, c: Pos2, col: Color32) {
    p.circle_filled(c + vec2(-2.2, 1.0), 4.6, col);
    p.circle_filled(c + vec2(2.2, 1.0), 4.6, col);
    p.circle_filled(c + vec2(0.0, 3.0), 4.2, col);
    tri(p, c, [(0.0, -3.5), (1.0, -7.5), (4.5, -6.5)], col);
}

/// Inline, flow-layout icon button for rows and panel headers.
pub fn small_icon_button(ui: &mut Ui, icon: Icon, col: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(4), ui.visuals().widgets.hovered.bg_fill);
    }
    paint(ui.painter(), icon, rect.center(), col, ui.visuals().panel_fill);
    resp
}
