//! Phần "nhìn" của kịch bản (`kich_ban.rs`): giữ ảnh egui (phông, ảnh nhỏ) từ `textures_delta`, đọc cây AccessKit
//! (chữ + ô của mọi nút/thanh/ô nhập) và vẽ giao diện egui bằng CPU đè lên ảnh 3D để chụp PNG — không cửa sổ.
//! Vẽ CPU: tam giác của `ctx.tessellate`, lấy mẫu ảnh gần nhất, trộn màu đã nhân alpha (như egui_wgpu).
use egui::epaint::{ClippedPrimitive, Primitive};
use egui::{accesskit, ColorImage, Context, Pos2, Rect, TextureId, TexturesDelta};
use std::collections::HashMap;
use xuong_ve::kieu::AnhRgba8;

/// Một ô trên cây AccessKit của khung gần nhất.
#[derive(Clone, Debug)]
pub struct Nut {
    pub chu: String,
    pub o: Rect,
    pub vai: accesskit::Role,
    pub bam_duoc: bool,
    /// (giá trị, nhỏ nhất, lớn nhất) của thanh trượt.
    pub so: Option<(f64, f64, f64)>,
}

/// Áp `textures_delta` của một lượt egui vào kho ảnh CPU.
pub fn ap_anh(kho: &mut HashMap<TextureId, ColorImage>, d: &TexturesDelta) {
    for (id, cac) in &d.set {
        for thay in cac {
            let egui::ImageData::Color(moi) = &thay.image;
            match (thay.pos, kho.get_mut(id)) {
                (Some([x0, y0]), Some(cu)) => {
                    let ([w, h], rong) = (moi.resolution(), cu.resolution()[0]);
                    for y in 0..h {
                        let (dau, dich) = (y * w, (y0 + y) * rong + x0);
                        cu.pixels_mut()[dich..dich + w].copy_from_slice(&moi.pixels()[dau..dau + w]);
                    }
                }
                _ => {
                    kho.insert(*id, ColorImage::clone(moi));
                }
            }
        }
    }
    for id in &d.free {
        kho.remove(id);
    }
}

/// Các ô của cây AccessKit, xếp từ trên xuống, trái sang phải.
pub fn doc_cay(cay: &accesskit::TreeUpdate) -> Vec<Nut> {
    let mut v: Vec<Nut> = cay
        .nodes
        .iter()
        .filter_map(|(_, n)| {
            let b = n.bounds()?;
            let chu = n.label().or(n.value()).unwrap_or("").trim().to_owned();
            let so = n.numeric_value().map(|x| (x, n.min_numeric_value().unwrap_or(0.0), n.max_numeric_value().unwrap_or(1.0)));
            let o = Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32));
            let bam_duoc = !n.is_disabled() && n.supports_action(accesskit::Action::Click);
            Some(Nut { chu, o, vai: n.role(), bam_duoc, so })
        })
        .collect();
    v.sort_by(|a, b| (a.o.min.y, a.o.min.x).partial_cmp(&(b.o.min.y, b.o.min.x)).unwrap_or(std::cmp::Ordering::Equal));
    v
}

/// Tìm ô theo chữ (khớp đúng trước, rồi chứa chữ), lọc bằng `hop`. Ô nằm ngoài màn `man` bị bỏ.
pub fn tim<'a>(ds: &'a [Nut], chu: &str, man: Rect, hop: impl Fn(&Nut) -> bool) -> Option<&'a Nut> {
    let ung = |n: &&Nut| hop(n) && man.contains(n.o.center());
    ds.iter().filter(ung).find(|n| n.chu == chu).or_else(|| ds.iter().filter(ung).find(|n| n.chu.contains(chu)))
}

/// Ảnh `rong × cao` (điểm ảnh = điểm egui): nền tối, ảnh 3D ở `vung` (nếu có), giao diện egui đè lên.
pub fn ghep_anh(rong: u32, cao: u32, ba_chieu: Option<(&AnhRgba8, Rect)>, ctx: &Context, hinh: Vec<egui::epaint::ClippedShape>, kho: &HashMap<TextureId, ColorImage>) -> AnhRgba8 {
    let mut dl = [24u8, 24, 24, 255].repeat((rong * cao) as usize);
    if let Some((a, v)) = ba_chieu {
        let (x0, y0) = (v.min.x.round().max(0.0) as u32, v.min.y.round().max(0.0) as u32);
        for y in 0..a.cao.min(cao.saturating_sub(y0)) {
            let n = a.rong.min(rong.saturating_sub(x0)) as usize * 4;
            let (dau, dich) = ((y * a.rong) as usize * 4, (((y0 + y) * rong + x0) * 4) as usize);
            dl[dich..dich + n].copy_from_slice(&a.dl[dau..dau + n]);
        }
    }
    for p in ctx.tessellate(hinh, 1.0) {
        ve_mot(&mut dl, rong, cao, &p, kho);
    }
    AnhRgba8 { rong, cao, dl, srgb: true }
}

/// Vẽ một lưới egui (tam giác) vào `dl`.
fn ve_mot(dl: &mut [u8], rong: u32, cao: u32, p: &ClippedPrimitive, kho: &HashMap<TextureId, ColorImage>) {
    let Primitive::Mesh(m) = &p.primitive else { return };
    let Some(anh) = kho.get(&m.texture_id) else { return };
    let cat = p.clip_rect.intersect(Rect::from_min_max(Pos2::ZERO, Pos2::new(rong as f32, cao as f32)));
    if !cat.is_positive() {
        return;
    }
    for t in m.indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| &m.vertices[i as usize]);
        let s = canh(a.pos, b.pos, c.pos);
        if s.abs() < 1e-8 {
            continue;
        }
        let (x0, x1) = (a.pos.x.min(b.pos.x).min(c.pos.x).max(cat.min.x), a.pos.x.max(b.pos.x).max(c.pos.x).min(cat.max.x));
        let (y0, y1) = (a.pos.y.min(b.pos.y).min(c.pos.y).max(cat.min.y), a.pos.y.max(b.pos.y).max(c.pos.y).min(cat.max.y));
        for y in (y0.floor() as u32)..(y1.ceil() as u32).min(cao) {
            for x in (x0.floor() as u32)..(x1.ceil() as u32).min(rong) {
                let q = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
                let (wa, wb, wc) = (canh(b.pos, c.pos, q) / s, canh(c.pos, a.pos, q) / s, canh(a.pos, b.pos, q) / s);
                if wa < 0.0 || wb < 0.0 || wc < 0.0 || !cat.contains(q) {
                    continue;
                }
                let uv = a.uv.to_vec2() * wa + b.uv.to_vec2() * wb + c.uv.to_vec2() * wc;
                let [w, h] = anh.resolution();
                let tx = anh.pixels()[((uv.y * h as f32) as usize).min(h - 1) * w + ((uv.x * w as f32) as usize).min(w - 1)];
                let mau = |k: usize| (a.color[k] as f32 * wa + b.color[k] as f32 * wb + c.color[k] as f32 * wc) * tx[k] as f32 / 255.0;
                tron(&mut dl[((y * rong + x) * 4) as usize..][..4], [mau(0), mau(1), mau(2), mau(3)]);
            }
        }
    }
}

/// Hàm cạnh (hai lần diện tích có dấu của tam giác a, b, q).
fn canh(a: Pos2, b: Pos2, q: Pos2) -> f32 {
    (b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x)
}

/// Trộn màu egui (sRGB đã nhân alpha) `src` lên điểm ảnh `dst`: dst = src + dst·(1 − αsrc), như egui_wgpu.
fn tron(dst: &mut [u8], src: [f32; 4]) {
    let con = 1.0 - src[3] / 255.0;
    for k in 0..3 {
        dst[k] = (src[k] + dst[k] as f32 * con).round().clamp(0.0, 255.0) as u8;
    }
}
