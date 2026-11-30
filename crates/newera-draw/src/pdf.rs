//! Vector PDF of a plan scene, at a true architectural scale or fitted to the
//! page, with a small title block, and the multi-page sets printing makes:
//! plans, tables and pictures. Written by hand: PDF 1.4, uncompressed content.
//!
//! Text is set in Ubuntu Light, the font the window itself draws with
//! (`epaint_default_fonts`, Ubuntu Font Licence, which allows embedding),
//! embedded whole as a Unicode `Type0` font with `Identity-H` glyph codes and
//! a `ToUnicode` map. Every language the window speaks — Cyrillic included —
//! and the inch fractions of imperial lengths print as they are written, and
//! the text can be searched and copied out of the PDF. The font has a single
//! weight; bold is drawn by stroking the glyphs as well as filling them.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Write as _;

use ab_glyph::{Font as _, FontRef, GlyphId};
use newera_core::Point2;

use crate::scene::{Align, Color, Primitive, Scene, Size};

/// Points per centimeter of paper.
const PT_PER_CM: f64 = 72.0 / 2.54;

/// The font the PDF's text is set in, and the name it goes by in the file.
const FONT: &[u8] = epaint_default_fonts::UBUNTU_LIGHT;
const FONT_NAME: &str = "Ubuntu-Light";

#[derive(Debug, Clone, PartialEq)]
pub struct PdfOptions {
    /// Paper size in centimeters `[width, height]` (A3 landscape by default).
    pub paper_cm: [f64; 2],
    pub margin_cm: f64,
    /// Drawing scale denominator (100 for 1:100); `None` fits the page.
    pub scale: Option<f64>,
    pub title: String,
    /// Size in points of one output pixel for pixel-sized strokes.
    pub pt_per_px: f64,
}

impl Default for PdfOptions {
    fn default() -> Self {
        Self {
            paper_cm: [42.0, 29.7],
            margin_cm: 1.0,
            scale: None,
            title: String::new(),
            pt_per_px: 0.45,
        }
    }
}

/// The embedded font, and the glyphs the pages have used so far: the
/// widths and the `ToUnicode` map list those.
struct Fonts {
    face: FontRef<'static>,
    /// Glyph id to the character it was used for.
    used: RefCell<BTreeMap<u16, char>>,
}

impl Fonts {
    /// The font, nothing set in it yet.
    fn new() -> Self {
        Self {
            face: FontRef::try_from_slice(FONT).expect("bundled font is valid"),
            used: RefCell::new(BTreeMap::new()),
        }
    }

    /// Font units per em.
    fn units(&self) -> f64 {
        f64::from(self.face.units_per_em().unwrap_or(1000.0))
    }

    /// The glyph a character is drawn with (0, the box, when the font has
    /// none).
    fn glyph(&self, c: char) -> u16 {
        self.face.glyph_id(c).0
    }

    /// A glyph's advance, in thousandths of an em.
    fn advance(&self, glyph: u16) -> f64 {
        f64::from(self.face.h_advance_unscaled(GlyphId(glyph))) * 1000.0 / self.units()
    }

    /// How wide `text` is at `size` points.
    fn width(&self, text: &str, size: f64) -> f64 {
        text.chars()
            .map(|c| self.advance(self.glyph(c)))
            .sum::<f64>()
            * size
            / 1000.0
    }

    /// `text` as a PDF hex string of two-byte glyph codes, its glyphs
    /// noted for the widths and the `ToUnicode` map.
    fn hex(&self, text: &str) -> String {
        let mut used = self.used.borrow_mut();
        let mut out = String::with_capacity(text.len() * 4 + 2);
        out.push('<');
        for c in text.chars() {
            let glyph = self.glyph(c);
            used.entry(glyph).or_insert(c);
            let _ = write!(out, "{glyph:04X}");
        }
        out.push('>');
        out
    }

    /// One run of text at `(x, y)`, or through the text matrix `tm` when
    /// it is turned; bold is the glyphs stroked as well as filled.
    fn show(
        &self,
        text: &str,
        size: f64,
        (r, g, b): (f64, f64, f64),
        bold: bool,
        tm: [f64; 6],
    ) -> String {
        let weight = if bold {
            format!("{r:.3} {g:.3} {b:.3} RG 2 Tr {:.3} w ", size * 0.035)
        } else {
            String::new()
        };
        let [a, bb, c, d, e, f] = tm;
        format!(
            "q BT /F1 {size:.2} Tf {r:.3} {g:.3} {b:.3} rg {weight}{a:.4} {bb:.4} {c:.4} {d:.4} {e:.2} {f:.2} Tm {} Tj ET Q\n",
            self.hex(text)
        )
    }

    /// Text set upright with its baseline starting at `(x, y)`.
    fn at(
        &self,
        text: &str,
        size: f64,
        color: (f64, f64, f64),
        bold: bool,
        x: f64,
        y: f64,
    ) -> String {
        self.show(text, size, color, bold, [1.0, 0.0, 0.0, 1.0, x, y])
    }

    /// The five objects of the font, numbered from `first`: the `Type0`
    /// font, its `CIDFontType2`, its descriptor, the font file and the
    /// `ToUnicode` map.
    fn objects(&self, first: usize) -> [Vec<u8>; 5] {
        let used = self.used.borrow();
        let [cid, descriptor, file, unicode] = [first + 1, first + 2, first + 3, first + 4];
        let type0 = format!(
            "<< /Type /Font /Subtype /Type0 /BaseFont /{FONT_NAME} /Encoding /Identity-H /DescendantFonts [{cid} 0 R] /ToUnicode {unicode} 0 R >>"
        );
        let mut widths = String::new();
        for glyph in used.keys() {
            let _ = write!(widths, "{glyph} [{:.0}] ", self.advance(*glyph));
        }
        let cid_font = format!(
            "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{FONT_NAME} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor {descriptor} 0 R /DW 1000 /W [{widths}] /CIDToGIDMap /Identity >>"
        );
        let scale = 1000.0 / self.units();
        let ascent = f64::from(self.face.ascent_unscaled()) * scale;
        let descent = f64::from(self.face.descent_unscaled()) * scale;
        let descriptor_body = format!(
            "<< /Type /FontDescriptor /FontName /{FONT_NAME} /Flags 32 /FontBBox [-200 {descent:.0} 1200 {ascent:.0}] /ItalicAngle 0 /Ascent {ascent:.0} /Descent {descent:.0} /CapHeight 693 /StemV 70 /FontFile2 {file} 0 R >>"
        );
        let mut file_body = format!(
            "<< /Length {} /Length1 {} >>\nstream\n",
            FONT.len(),
            FONT.len()
        )
        .into_bytes();
        file_body.extend_from_slice(FONT);
        file_body.extend_from_slice(b"\nendstream");
        let mut cmap = String::from(
            "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
        );
        let entries: Vec<(&u16, &char)> = used.iter().collect();
        for chunk in entries.chunks(100) {
            let _ = writeln!(cmap, "{} beginbfchar", chunk.len());
            for (glyph, c) in chunk {
                let mut utf16 = [0u16; 2];
                let mut units = String::new();
                for u in c.encode_utf16(&mut utf16).iter() {
                    let _ = write!(units, "{u:04X}");
                }
                let _ = writeln!(cmap, "<{glyph:04X}> <{units}>");
            }
            cmap.push_str("endbfchar\n");
        }
        cmap.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
        let unicode_body = format!("<< /Length {} >>\nstream\n{cmap}endstream", cmap.len());
        [
            type0.into_bytes(),
            cid_font.into_bytes(),
            descriptor_body.into_bytes(),
            file_body,
            unicode_body.into_bytes(),
        ]
    }
}

fn rgb(c: Color) -> (f64, f64, f64) {
    // Translucent colors are flattened onto white paper.
    let a = f64::from(c.0[3]) / 255.0;
    let f = |v: u8| (f64::from(v) / 255.0).mul_add(a, 1.0 - a);
    (f(c.0[0]), f(c.0[1]), f(c.0[2]))
}

/// The ink of headings and table text.
const INK: (f64, f64, f64) = (0.1, 0.1, 0.12);

/// One page of a printed set, or more than one when a table runs long.
#[derive(Debug, Clone, PartialEq)]
pub enum PdfPage<'a> {
    /// A plan scene, at the options' scale or fitted to the page.
    Plan(&'a Scene),
    /// A table with a heading row, split over as many pages as it takes;
    /// `widths` are the columns' shares of the page width.
    Table {
        title: String,
        columns: Vec<String>,
        widths: Vec<f64>,
        rows: Vec<Vec<String>>,
    },
    /// A JPEG picture (a 3D view), fitted to the page under a title.
    Image {
        title: String,
        jpeg: Vec<u8>,
        width: u32,
        height: u32,
    },
}

/// Renders the scene to PDF bytes.
pub fn to_pdf(scene: &Scene, options: &PdfOptions) -> Vec<u8> {
    to_pdf_pages(&[PdfPage::Plan(scene)], options)
}

/// One page as written: its drawing, and the picture it shows, if any.
struct Written {
    content: String,
    image: Option<(Vec<u8>, u32, u32)>,
}

/// Renders several pages — plans, tables, pictures — into one PDF, every
/// page on the options' paper with the same title block.
pub fn to_pdf_pages(pages: &[PdfPage<'_>], options: &PdfOptions) -> Vec<u8> {
    let fonts = Fonts::new();
    let mut written = Vec::new();
    for page in pages {
        match page {
            PdfPage::Plan(scene) => written.push(Written {
                content: plan_content(&fonts, scene, options),
                image: None,
            }),
            PdfPage::Table {
                title,
                columns,
                widths,
                rows,
            } => written.extend(
                table_contents(&fonts, title, columns, widths, rows, options)
                    .into_iter()
                    .map(|content| Written {
                        content,
                        image: None,
                    }),
            ),
            PdfPage::Image {
                title,
                jpeg,
                width,
                height,
            } => written.push(Written {
                content: image_content(&fonts, title, *width, *height, options),
                image: Some((jpeg.clone(), *width, *height)),
            }),
        }
    }
    if written.is_empty() {
        written.push(Written {
            content: title_block(&fonts, options, ""),
            image: None,
        });
    }
    write_document(&fonts, &written, options)
}

/// The first object of the font; objects 1 and 2 are the catalog and the
/// page tree, 3 to 7 the font, and the pages follow.
const FONT_OBJECT: usize = 3;

/// Lays the objects out: catalog, page tree, the font, then each page with
/// its content stream and picture.
fn write_document(fonts: &Fonts, pages: &[Written], options: &PdfOptions) -> Vec<u8> {
    let [paper_w, paper_h] = options.paper_cm.map(|v| v * PT_PER_CM);
    let mut objects: Vec<Vec<u8>> = vec![Vec::new(); FONT_OBJECT + 4];
    let mut kids = Vec::new();
    for page in pages {
        let page_id = objects.len() + 1;
        let content_id = page_id + 1;
        let image_id = content_id + 1;
        kids.push(format!("{page_id} 0 R"));
        let xobject = if page.image.is_some() {
            format!(" /XObject << /Im1 {image_id} 0 R >>")
        } else {
            String::new()
        };
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {paper_w:.2} {paper_h:.2}] /Resources << /Font << /F1 {FONT_OBJECT} 0 R >>{xobject} >> /Contents {content_id} 0 R >>"
        ).into_bytes());
        objects.push(
            format!(
                "<< /Length {} >>\nstream\n{}endstream",
                page.content.len(),
                page.content
            )
            .into_bytes(),
        );
        if let Some((jpeg, w, h)) = &page.image {
            let mut body = format!(
                "<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
                jpeg.len()
            )
            .into_bytes();
            body.extend_from_slice(jpeg);
            body.extend_from_slice(b"\nendstream");
            objects.push(body);
        }
    }
    objects[0] = b"<< /Type /Catalog /Pages 2 0 R >>".to_vec();
    objects[1] = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        kids.join(" "),
        kids.len()
    )
    .into_bytes();
    for (k, body) in fonts.objects(FONT_OBJECT).into_iter().enumerate() {
        objects[FONT_OBJECT - 1 + k] = body;
    }
    let mut out = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::with_capacity(objects.len());
    for (i, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for offset in offsets {
        let _ = writeln!(table, "{offset:010} 00000 n ");
    }
    let _ = write!(
        table,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    );
    out.extend_from_slice(table.as_bytes());
    out
}

/// Height of the title block at the foot of every page, points.
const TITLE_H: f64 = 1.2 * PT_PER_CM;

/// The rule and the title at the foot of a page, with `right` (the scale,
/// a page number) at its right end.
fn title_block(fonts: &Fonts, options: &PdfOptions, right: &str) -> String {
    let [paper_w, _] = options.paper_cm.map(|v| v * PT_PER_CM);
    let margin = options.margin_cm * PT_PER_CM;
    let rule = margin + TITLE_H - 6.0;
    let right = if right.is_empty() {
        "3D New Era AI".to_owned()
    } else {
        format!("{right} · 3D New Era AI")
    };
    let mut content = format!(
        "0.2 0.2 0.25 RG 0.6 w {margin:.2} {rule:.2} m {:.2} {rule:.2} l S\n",
        paper_w - margin
    );
    content.push_str(&fonts.at(&options.title, 10.0, INK, true, margin, margin + 4.0));
    content.push_str(&fonts.at(
        &right,
        9.0,
        (0.3, 0.3, 0.33),
        false,
        paper_w - margin - fonts.width(&right, 9.0),
        margin + 4.0,
    ));
    content
}

/// Text cut to fit `width` points at `size` points, with an ellipsis.
fn fitted(fonts: &Fonts, text: &str, size: f64, width: f64) -> String {
    if fonts.width(text, size) <= width {
        return text.to_owned();
    }
    let mut cut = String::new();
    for c in text.chars() {
        cut.push(c);
        if fonts.width(&cut, size) + fonts.width("…", size) > width {
            cut.pop();
            break;
        }
    }
    cut.push('…');
    cut
}

/// A table over as many pages as its rows take: the title and the heading
/// row on each, rows striped.
fn table_contents(
    fonts: &Fonts,
    title: &str,
    columns: &[String],
    widths: &[f64],
    rows: &[Vec<String>],
    options: &PdfOptions,
) -> Vec<String> {
    let [paper_w, paper_h] = options.paper_cm.map(|v| v * PT_PER_CM);
    let margin = options.margin_cm * PT_PER_CM;
    let size = 8.0;
    let line = size * 1.6;
    let width = paper_w - 2.0 * margin;
    let total: f64 = widths.iter().sum::<f64>().max(1e-9);
    let mut xs = vec![margin];
    for w in widths {
        xs.push(xs.last().copied().unwrap_or(margin) + w / total * width);
    }
    let top = paper_h - margin;
    let heading_y = top - 22.0;
    let first_row = heading_y - line;
    let bottom = margin + TITLE_H + 4.0;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let per_page = (((first_row - bottom) / line).floor().max(1.0)) as usize;
    let chunks: Vec<&[Vec<String>]> = if rows.is_empty() {
        vec![&[]]
    } else {
        rows.chunks(per_page).collect()
    };
    let pages = chunks.len();
    let cells = |content: &mut String, y: f64, values: &[String], bold: bool| {
        for (k, value) in values.iter().enumerate().take(xs.len() - 1) {
            let text = fitted(fonts, value, size, xs[k + 1] - xs[k] - 4.0);
            content.push_str(&fonts.at(&text, size, INK, bold, xs[k] + 2.0, y));
        }
    };
    chunks
        .iter()
        .enumerate()
        .map(|(n, chunk)| {
            let mut content = fonts.at(title, 12.0, INK, true, margin, top - 10.0);
            let _ = writeln!(
                content,
                "0.88 0.89 0.92 rg {margin:.2} {:.2} {width:.2} {line:.2} re f",
                heading_y - size * 0.45
            );
            cells(&mut content, heading_y, columns, true);
            for (i, row) in chunk.iter().enumerate() {
                #[allow(clippy::cast_precision_loss)]
                let y = first_row - i as f64 * line;
                if i % 2 == 1 {
                    let _ = writeln!(
                        content,
                        "0.96 0.96 0.97 rg {margin:.2} {:.2} {width:.2} {line:.2} re f",
                        y - size * 0.45
                    );
                }
                cells(&mut content, y, row, false);
            }
            content.push_str(&title_block(fonts, options, &format!("{}/{pages}", n + 1)));
            content
        })
        .collect()
}

/// A picture fitted to the page between its title and the title block.
fn image_content(
    fonts: &Fonts,
    title: &str,
    width: u32,
    height: u32,
    options: &PdfOptions,
) -> String {
    let [paper_w, paper_h] = options.paper_cm.map(|v| v * PT_PER_CM);
    let margin = options.margin_cm * PT_PER_CM;
    let top = paper_h - margin - 22.0;
    let (avail_w, avail_h) = (paper_w - 2.0 * margin, top - margin - TITLE_H);
    let (w, h) = (f64::from(width.max(1)), f64::from(height.max(1)));
    let fit = (avail_w / w).min(avail_h / h);
    let (dw, dh) = (w * fit, h * fit);
    let (x, y) = (
        margin + (avail_w - dw) / 2.0,
        margin + TITLE_H + (avail_h - dh) / 2.0,
    );
    let mut content = fonts.at(title, 12.0, INK, true, margin, paper_h - margin - 10.0);
    let _ = writeln!(content, "q {dw:.2} 0 0 {dh:.2} {x:.2} {y:.2} cm /Im1 Do Q");
    content.push_str(&title_block(fonts, options, ""));
    content
}

/// The drawing of a plan scene with its title block.
fn plan_content(fonts: &Fonts, scene: &Scene, options: &PdfOptions) -> String {
    let [paper_w, paper_h] = options.paper_cm.map(|v| v * PT_PER_CM);
    let margin = options.margin_cm * PT_PER_CM;
    let title_h = TITLE_H;
    let (min, max) = scene
        .bounds()
        .unwrap_or((Point2::new(0.0, 0.0), Point2::new(100.0, 100.0)));
    let (draw_w, draw_h) = ((max.x - min.x).max(1.0), (max.y - min.y).max(1.0));
    let (avail_w, avail_h) = (paper_w - 2.0 * margin, paper_h - 2.0 * margin - title_h);
    // Points per plan centimeter.
    let fit = (avail_w / draw_w).min(avail_h / draw_h);
    let scale = options
        .scale
        .map_or(fit, |denominator| PT_PER_CM / denominator.max(1.0));
    let (ox, oy) = (
        margin + (avail_w - draw_w * scale) / 2.0,
        margin + title_h + (avail_h - draw_h * scale) / 2.0,
    );
    let to = |p: Point2| (ox + (p.x - min.x) * scale, oy + (max.y - p.y) * scale);
    let size_pt = |s: Size| match s {
        Size::Px(px) => f64::from(px) * options.pt_per_px,
        Size::Cm(cm) => cm * scale,
    };

    let mut content = String::from("1 J 1 j\n");
    for item in &scene.items {
        match &item.primitive {
            Primitive::Fill { points, color, .. } if points.len() >= 3 => {
                let (r, g, b) = rgb(*color);
                let _ = writeln!(content, "{r:.3} {g:.3} {b:.3} rg");
                for (i, p) in points.iter().enumerate() {
                    let (x, y) = to(*p);
                    let _ = writeln!(content, "{x:.2} {y:.2} {}", if i == 0 { "m" } else { "l" });
                }
                content.push_str("h f\n");
            }
            Primitive::Line {
                points,
                closed,
                color,
                width,
            } if points.len() >= 2 => {
                let (r, g, b) = rgb(*color);
                let _ = writeln!(
                    content,
                    "{r:.3} {g:.3} {b:.3} RG {:.3} w",
                    size_pt(*width).max(0.1)
                );
                for (i, p) in points.iter().enumerate() {
                    let (x, y) = to(*p);
                    let _ = writeln!(content, "{x:.2} {y:.2} {}", if i == 0 { "m" } else { "l" });
                }
                content.push_str(if *closed { "h S\n" } else { "S\n" });
            }
            Primitive::Text {
                text,
                position,
                size,
                color,
                align,
                angle,
                look,
            } => {
                // Primitive sizes are glyph heights; the font's is ~1.15 em.
                let em = size_pt(*size) / 1.15;
                if em < 0.8 {
                    continue;
                }
                let (r, g, b) = rgb(*color);
                let (x, y) = to(*position);
                let a = -angle.to_radians();
                let (sin, cos) = a.sin_cos();
                let lines: Vec<&str> = text.lines().collect();
                #[allow(clippy::cast_precision_loss)]
                let n = lines.len() as f64;
                let leading = em * 1.2;
                // Baseline of the first line relative to the anchor (y up).
                let first = match align {
                    Align::Center => (n - 1.0) * leading / 2.0 - em * 0.35,
                    Align::Above => (n - 1.0) * leading + em * 0.25,
                    Align::BaselineLeft | Align::BaselineCenter | Align::BaselineRight => {
                        (n - 1.0) * leading
                    }
                };
                for (i, line) in lines.iter().enumerate() {
                    let width = fonts.width(line, em);
                    let dx = -width * f64::from(align.horizontal());
                    #[allow(clippy::cast_precision_loss)]
                    let dy = first - i as f64 * leading;
                    let (tx, ty) = (x + dx * cos - dy * sin, y + dx * sin + dy * cos);
                    content.push_str(&fonts.show(
                        line,
                        em,
                        (r, g, b),
                        look.bold,
                        [cos, sin, -sin, cos, tx, ty],
                    ));
                }
            }
            _ => {}
        }
    }

    let scale_text = options.scale.map_or_else(
        || format!("Escala aprox. 1:{:.0}", PT_PER_CM / scale),
        |d| format!("Escala 1:{d:.0}"),
    );
    content.push_str(&title_block(fonts, options, &scale_text));
    content
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{SceneOptions, plan_scene};
    use newera_core::{Home, Label, Room, Wall};

    /// The glyph codes `text` is written with, without the brackets of a
    /// string of its own: what a longer run of text contains.
    fn codes(fonts: &Fonts, text: &str) -> String {
        fonts.hex(text).trim_matches(['<', '>']).to_owned()
    }

    #[test]
    fn writes_a_structurally_valid_pdf_with_accents() {
        let mut home = Home::default();
        let pts = [(0.0, 0.0), (500.0, 0.0), (500.0, 400.0), (0.0, 400.0)];
        for i in 0..4 {
            let (a, b) = (pts[i], pts[(i + 1) % 4]);
            let id = home.new_wall_id();
            home.walls
                .push(Wall::new(id, Point2::new(a.0, a.1), Point2::new(b.0, b.1)));
        }
        let id = home.new_room_id();
        home.rooms.push(Room::new(
            id,
            "Cômodo — área",
            pts.iter().map(|&(x, y)| Point2::new(x, y)).collect(),
        ));
        let id = home.new_label_id();
        home.labels.push(Label {
            id,
            text: "Tomada (baixa)".into(),
            position: Point2::new(100.0, 100.0),
            ..Label::default()
        });
        let scene = plan_scene(&home, &SceneOptions::default());
        let pdf = to_pdf(
            &scene,
            &PdfOptions {
                scale: Some(50.0),
                title: "Casa".into(),
                ..PdfOptions::default()
            },
        );
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.starts_with("%PDF-1.4"));
        assert!(text.trim_end().ends_with("%%EOF"));
        // Every text is glyph codes of the embedded font.
        let fonts = Fonts::new();
        assert!(
            text.contains(&codes(&fonts, "Cômodo — área")),
            "accents encoded"
        );
        assert!(text.contains(&codes(&fonts, "Tomada (baixa)")));
        assert!(text.contains(&codes(&fonts, "Escala 1:50")));
        // The xref offset points at the table.
        let start = text.rfind("startxref\n").unwrap() + 10;
        let offset: usize = text[start..].lines().next().unwrap().parse().unwrap();
        assert!(pdf[offset..].starts_with(b"xref"));
    }

    /// A set of pages: the plan, a table long enough to take two pages, and
    /// a picture — each a page object the tree counts, the picture an
    /// image the page draws.
    #[test]
    fn writes_plan_table_and_picture_pages() {
        let scene = plan_scene(&Home::default(), &SceneOptions::default());
        let rows: Vec<Vec<String>> = (0..100)
            .map(|i| vec![format!("Peça {i}"), "sofa".into()])
            .collect();
        let jpeg = {
            let mut out = std::io::Cursor::new(Vec::new());
            image::RgbImage::from_pixel(4, 2, image::Rgb([200, 100, 50]))
                .write_to(&mut out, image::ImageFormat::Jpeg)
                .unwrap();
            out.into_inner()
        };
        let pdf = to_pdf_pages(
            &[
                PdfPage::Plan(&scene),
                PdfPage::Table {
                    title: "Lista de móveis".into(),
                    columns: vec!["Nome".into(), "Catálogo".into()],
                    widths: vec![3.0, 1.0],
                    rows,
                },
                PdfPage::Image {
                    title: "Vista 3D".into(),
                    jpeg,
                    width: 4,
                    height: 2,
                },
            ],
            &PdfOptions {
                paper_cm: [21.0, 29.7],
                ..PdfOptions::default()
            },
        );
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("/Count 4"), "plan, two table pages, picture");
        let fonts = Fonts::new();
        assert!(text.contains(&codes(&fonts, "Lista de móveis")));
        assert!(
            text.contains(&codes(&fonts, "Peça 99")),
            "the last row is on a page"
        );
        assert!(text.contains("/Filter /DCTDecode"));
        assert!(text.contains("/Im1 Do"));
        assert!(text.contains(&codes(&fonts, "1/2 · 3D New Era AI")));
        let start = text.rfind("startxref\n").unwrap() + 10;
        let offset: usize = text[start..].lines().next().unwrap().parse().unwrap();
        assert!(pdf[offset..].starts_with(b"xref"));
    }

    /// Text too long for its column is cut with an ellipsis.
    #[test]
    fn long_cells_are_cut_to_their_column() {
        let fonts = Fonts::new();
        assert_eq!(fitted(&fonts, "Sofá", 8.0, 100.0), "Sofá");
        let cut = fitted(&fonts, "Uma mesa de jantar muito comprida", 8.0, 30.0);
        assert!(cut.ends_with('…') && cut.chars().count() < 12, "{cut}");
        assert!(fonts.width(&cut, 8.0) <= 30.0);
    }

    /// Cyrillic, Portuguese accents and inch fractions are set in the
    /// embedded font: each has a glyph of its own (none falls back to the
    /// empty box), the font file is in the PDF, and the `ToUnicode` map
    /// gives the text back.
    #[test]
    fn every_script_the_window_speaks_is_embedded() {
        let text = "Список мебели · Ґанок · Cômodo 2'3⅜\" ⅛ ⅞";
        let fonts = Fonts::new();
        assert!(
            text.chars()
                .filter(|c| !c.is_whitespace())
                .all(|c| fonts.glyph(c) != 0),
            "a glyph for every character"
        );
        let pdf = to_pdf_pages(
            &[PdfPage::Table {
                title: text.into(),
                columns: vec!["Назва".into()],
                widths: vec![1.0],
                rows: vec![vec!["Диван".into()]],
            }],
            &PdfOptions {
                title: "Дім".into(),
                ..PdfOptions::default()
            },
        );
        let raw = String::from_utf8_lossy(&pdf);
        assert!(raw.contains("/Subtype /Type0") && raw.contains("/Identity-H"));
        assert!(raw.contains("/FontFile2") && raw.contains("/ToUnicode"));
        assert!(!raw.contains("/Helvetica"));
        assert!(raw.contains(&codes(&fonts, text)));
        // "С" is U+0421, mapped back from its glyph.
        let glyph = fonts.glyph('С');
        assert!(raw.contains(&format!("<{glyph:04X}> <0421>")));
        assert!(
            !raw.contains(") Tj"),
            "no text written as a one-byte string, where it fell back to ?"
        );
    }
}
