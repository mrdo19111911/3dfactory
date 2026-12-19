//! Đường cong của từng lọn tóc: mọc từ gốc theo trường hướng (rơi + rẽ ngôi / chải ra sau / gom về búi), luôn ở ngoài
//! da ≥ bề dày lớp của nó, rồi lấy mẫu lại đều + thêm sóng. O(số lọn · số bước) truy vấn kc, chia luồng theo lọn.

use crate::kieu::{TruongKc, Vec3};
use crate::sinh_dau::MocDau;
use crate::sinh_kieu::{KieuSinh, Ngau};

/// Bước mọc (m).
const BUOC: f32 = 0.008;
/// Khe tối thiểu tóc với da ngoài vùng đầu (cổ, vai, lưng): chừa chỗ cho áo.
const KHE_THAN: f32 = 0.010;

/// Một lọn: các điểm cách đều gốc → ngọn, hướng bề ngang tại mỗi điểm, bề rộng, loại ô ảnh, số ngẫu nhiên riêng.
#[derive(Clone, Debug, Default)]
pub struct Lon {
    pub diem: Vec<Vec3>,
    pub ngang: Vec<Vec3>,
    /// Pháp tuyến da gần nhất × mức theo khối (gần da 0,75 → xa 0): tô sáng theo khối tóc, không lộ từng thẻ.
    pub ngoai: Vec<Vec3>,
    pub rong: f32,
    /// 0 dày, 1 vừa, 2 thưa (chọn ô ảnh).
    pub loai: u32,
    pub hat: u64,
}

fn tron(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Mọi lọn của kiểu `k`.
pub fn moc_toc<D: TruongKc + Sync>(k: &KieuSinh, dau: &MocDau, da: &D) -> Vec<Lon> {
    let goc = dau.rai_goc(k.so_lon as usize, da);
    let bui = (k.bui[1] > 0.0).then(|| dau.goc_bui(k, da).0);
    let so_luong = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    let moi = goc.len().div_ceil(so_luong).max(1);
    let mut ra: Vec<Lon> = vec![Lon::default(); goc.len()];
    std::thread::scope(|pv| {
        for (c, (g, r)) in goc.chunks(moi).zip(ra.chunks_mut(moi)).enumerate() {
            pv.spawn(move || {
                for (i, (&(p, n), o)) in g.iter().zip(r).enumerate() {
                    *o = moc_mot(k, dau, da, bui, p, n, (c * moi + i) as u64);
                }
            });
        }
    });
    ra.retain(|l| l.diem.len() >= 2);
    ra
}

/// Tham số riêng của một lọn.
struct Rieng {
    /// Bề dày lớp (m): gốc càng cao lọn càng nằm ngoài.
    day: f32,
    y_ngon: f32,
    mai: bool,
    ben: f32,
    /// Qua vai: +1 rơi trước ngực, −1 rơi sau lưng.
    truoc: f32,
    /// Làn trước ngực: cách giữa người (m).
    lan: f32,
}

fn moc_mot<D: TruongKc>(k: &KieuSinh, dau: &MocDau, da: &D, bui: Option<Vec3>, goc: Vec3, n: Vec3, hat: u64) -> Lon {
    let mut ng = Ngau(hat.wrapping_mul(0x1234_5678_9ABC_DEF1) ^ 77);
    let pv = dau.phuong_vi(goc);
    let cao_goc = tron(0.2, 1.0, (goc.y - dau.cam) / dau.cao);
    let loai = match hat % 20 { 0..=9 => 0, 10..=15 => 1, _ => 2 };
    let x_ngoi = dau.tam.x + k.ngoi.unwrap_or(0.0);
    let mai = k.mai > 0.0 && pv < k.mai && goc.y < dau.y(0.97) && goc.z > dau.tam.z;
    let y_ngon = if mai { k.y_mai + 0.015 * ng.hai() } else { k.y_ngon + k.lech_ngon * ng.hai() };
    let r = Rieng {
        day: 0.0025 + if mai { 0.5 } else { 1.0 } * k.phong * (0.25 + 0.75 * cao_goc) * (0.55 + 0.5 * ng.so()) + loai as f32 * 0.0015,
        y_ngon: dau.y(y_ngon),
        mai,
        ben: if goc.x >= x_ngoi { 1.0 } else { -1.0 },
        truoc: if pv < 68.0 + 20.0 * ng.hai() { 1.0 } else { -1.0 },
        // gốc càng sát trán làn càng vào trong: các lọn toả ra cạnh nhau, không bắt chéo
        lan: 0.045 + 0.095 * (0.6 * (pv / 88.0).min(1.0) + 0.4 * ng.so()),
    };
    let tho = di(k, dau, da, bui, goc, n, &r);
    let mut l = lay_lai(&tho, k.so_doan as usize + 1, da);
    if k.song[0] > 0.0 && !mai {
        song(k, &mut l, dau, da, &mut ng);
    }
    let hep = if loai == 2 { 0.7 } else { 1.0 };
    Lon { rong: k.rong * hep * (0.85 + 0.3 * ng.so()), loai, hat, ..l }
}

/// Hướng muốn đi tại `p` (pháp tuyến da gần nhất `n`, cách da `d`).
fn truong(k: &KieuSinh, dau: &MocDau, bui: Option<Vec3>, p: Vec3, n: Vec3, d: f32, r: &Rieng) -> Vec3 {
    let gan = 1.0 - tron(0.015, 0.05, d);
    let mut f = Vec3::NEG_Y;
    let cao = (p.y - dau.cam) / dau.cao;
    if let Some(b) = bui {
        f = (b - p).normalize_or(Vec3::NEG_Y);
    } else if r.mai {
        f += Vec3::Z * 1.2 * n.y.max(0.0);
    } else {
        let dinh = n.y.max(0.0) * tron(0.2, 0.5, cao); // chỉ trên đầu, không phải mặt ngửa của vai
        match k.ngoi {
            Some(_) => f += Vec3::new(r.ben * 2.2 * dinh, 0.0, -0.5 * dinh),
            None => f += Vec3::NEG_Z * 2.0 * dinh,
        }
        // không rơi vào mặt: phía trước, dưới đường chân tóc → rẽ sang bên và ra sau
        let pv = dau.phuong_vi(p);
        let mat = (1.0 - tron(62.0, 82.0, pv)) * tron(-0.25, 0.1, cao);
        let ngang = Vec3::new(p.z - dau.tam.z, 0.0, -(p.x - dau.tam.x)) * r.ben;
        f += ngang.normalize_or(Vec3::ZERO) * 2.5 * mat;
        // dưới chỗ rộng nhất của đầu: khép nhẹ về cổ thay vì rủ thẳng đứng như mũ (tóc dài nằm trên vai: hầu như không khép)
        let qua_vai = tron(0.0, 0.25, -k.y_ngon);
        let truc = Vec3::new(dau.tam.x - p.x, 0.0, dau.tam.z - p.z).normalize_or(Vec3::ZERO);
        f += truc * (0.25 - 0.2 * qua_vai) * (1.0 - tron(0.3, 0.55, cao)) * tron(r.day, r.day + 0.02, d);
        // tóc chạm vai: từ ngang tai đã ngả dần ra trước ngực hoặc sau lưng, không rơi thẳng lên vai rồi cuộn lại
        let (z, tren_vai) = (p.z - dau.tam.z, tron(-0.4, -0.15, cao));
        f.z += if r.truoc > 0.0 { 0.25 * tren_vai * (1.0 - tron(0.0, 0.05, z)) } else { -0.7 * tron(-0.1, -0.03, z) } * (1.0 - tron(-0.1, 0.5, cao)) * qua_vai;
        if cao < 0.1 {
            f += Vec3::Z * r.truoc * 2.0 * tron(0.35, 0.8, n.y) * (1.0 - tron(0.02, 0.12, d));
            // qua khỏi vai: rủ áp vào ngực/lưng, tới chỗ da quay xuống (dưới ngực) thì buông thẳng
            let can = KHE_THAN + r.day + 0.8 * k.song[0];
            f.z -= n.z * 2.0 * (1.0 - tren_vai) * tron(can, can + 0.02, d) * tron(-0.3, 0.1, n.y);
        }
        // phía trước: mỗi lọn một làn (chừa giữa ngực, xoè thành rèm từ ngang tai); phía sau: giữ trong bề ngang lưng
        let x = p.x - dau.tam.x;
        let lech = ((r.lan - x.abs()) / 0.04).clamp(-1.0, 1.0);
        let xoe = if r.truoc > 0.0 { 0.5 * lech * qua_vai } else { -1.2 * tron(0.11, 0.17, x.abs()) };
        f.x += x.signum() * xoe * (1.0 - tron(0.0, if xoe > 0.0 { 0.45 } else { 0.1 }, cao));
    }
    // ôm hộp sọ: lọn bay xa hơn bề dày lớp của nó thì kéo lại (chỉ trên phần sọ còn ngửa lên; dưới đó tóc rủ thẳng)
    let om = if r.mai { 1.5 } else { 1.2 * tron(-0.2, 0.15, n.y) };
    f -= n * tron(r.day, r.day + 0.03, d) * if cao > 0.0 { om } else { 0.0 };
    // gần da: bỏ phần đâm vào da
    let vao = f.dot(n).min(0.0);
    (f - n * vao * gan).normalize_or(Vec3::NEG_Y)
}

/// Đẩy `p` ra khỏi da một khoảng `s`. Trên vai (`vai`, mặt ngửa) chỉ đẩy lên và ra trước/sau: đẩy theo đúng pháp tuyến
/// của vai dốc sẽ lùa tóc dạt dần ra cánh tay.
fn day_ra(p: Vec3, n: Vec3, s: f32, truoc: f32, vai: bool) -> Vec3 {
    if !vai {
        return p + n * s;
    }
    let m = Vec3::new(n.x * (1.0 - tron(0.1, 0.4, n.y)), n.y, n.z + truoc * 0.6 * n.y.max(0.0)).normalize_or(n);
    p + m * (s / m.dot(n).max(0.35))
}

fn di<D: TruongKc>(k: &KieuSinh, dau: &MocDau, da: &D, bui: Option<Vec3>, goc: Vec3, n0: Vec3, r: &Rieng) -> Vec<Vec3> {
    let mut p = goc + n0 * 0.0015;
    let mut ds = vec![p];
    let mut h = (truong(k, dau, bui, p, n0, 0.0, r) + n0 * 0.5).normalize();
    let toi_da = ((goc.y - r.y_ngon).abs() * 1.5 + 0.35) / BUOC;
    for i in 0..toi_da as usize {
        let (d, n) = da.kc(p);
        let mut f = truong(k, dau, bui, p, n, d, r);
        let con = p.y - r.y_ngon;
        if k.cup > 0.0 && bui.is_none() && !r.mai && con < 0.06 {
            let vao = Vec3::new(dau.tam.x - p.x, 0.0, dau.tam.z - 0.02 - p.z).normalize_or(Vec3::ZERO);
            f = (f + vao * k.cup * (1.0 - con / 0.06)).normalize();
        }
        h = h.lerp(f, 0.35).normalize_or(f);
        p += h * BUOC;
        // bề dày lớp lớn dần trong 7 cm đầu; dưới cằm ít nhất KHE_THAN và chừa chỗ cho biên độ sóng
        let s = (i + 1) as f32 * BUOC;
        let day = 0.0015 + (r.day - 0.0015) * tron(0.0, 0.07, s);
        let can = if p.y < dau.cam { day.max(KHE_THAN + 0.3 * r.day + 0.8 * k.song[0]) } else { day };
        let (d, n) = da.kc(p);
        if d < can {
            p = day_ra(p, n, can - d, r.truoc, p.y < dau.cam);
        }
        if let Some(b) = bui {
            if p.distance(b) < 0.8 * k.bui[1] {
                ds.push(p);
                break;
            }
        }
        if p.y <= r.y_ngon && bui.is_none() {
            break;
        }
        ds.push(p);
    }
    ds
}

/// Lấy mẫu lại `m` điểm cách đều dọc đường + hướng bề ngang chuyển song song, kéo dần về mặt da.
fn lay_lai<D: TruongKc>(tho: &[Vec3], m: usize, da: &D) -> Lon {
    let mut dai = vec![0.0f32; tho.len()];
    for i in 1..tho.len() {
        dai[i] = dai[i - 1] + tho[i].distance(tho[i - 1]);
    }
    let tong = dai[tho.len() - 1];
    if tong < 0.015 {
        return Lon::default();
    }
    let mut j = 1;
    let diem: Vec<Vec3> = (0..m)
        .map(|i| {
            let s = tong * i as f32 / (m - 1) as f32;
            while j + 1 < tho.len() && dai[j] < s {
                j += 1;
            }
            tho[j - 1].lerp(tho[j], ((s - dai[j - 1]) / (dai[j] - dai[j - 1]).max(1e-9)).clamp(0.0, 1.0))
        })
        .collect();
    let (mut ngang, mut ngoai) = (Vec::with_capacity(m), Vec::with_capacity(m));
    let mut b = Vec3::ZERO;
    for i in 0..m {
        let t = (diem[(i + 1).min(m - 1)] - diem[i.saturating_sub(1)]).normalize_or(Vec3::NEG_Y);
        let (d, n) = da.kc(diem[i]);
        let moi = t.cross(n).normalize_or(b);
        let w = if i == 0 { 1.0 } else { 0.35 * (1.0 - tron(0.01, 0.06, d)) + 0.03 };
        b = b.lerp(moi, w);
        b = (b - t * b.dot(t)).normalize_or(moi);
        ngang.push(b);
        ngoai.push(n * 0.75 * (1.0 - tron(0.03, 0.09, d)));
    }
    Lon { diem, ngang, ngoai, ..Default::default() }
}

/// Sóng: dời theo bề ngang và pháp tuyến thẻ, rồi đẩy lại ra da. Pha tính theo ĐỘ CAO (không theo độ dài từ gốc: gốc
/// cao thấp khác nhau thì lệch cả bước sóng) nên các lọn cạnh nhau uốn cùng nhịp thành lọn lớn.
fn song<D: TruongKc>(k: &KieuSinh, l: &mut Lon, dau: &MocDau, da: &D, ng: &mut Ngau) {
    let m = l.diem.len();
    let Some(&g) = l.diem.first() else { return };
    let pv = (g.x - dau.tam.x).atan2(g.z - dau.tam.z);
    let pha = pv * 0.7 + 0.3 * ng.hai();
    let goc = l.diem.clone();
    for i in 1..m {
        let t = (goc[(i + 1).min(m - 1)] - goc[i - 1]).normalize_or(Vec3::NEG_Y);
        let (u, b) = (i as f32 / (m - 1) as f32, l.ngang[i]);
        let a = k.song[0] * tron(k.song[2], k.song[2] + 0.3, u);
        let w = std::f32::consts::TAU * (dau.cam - goc[i].y) / k.song[1] + pha;
        let p = goc[i] + b * (a * w.sin()) + t.cross(b) * (a * 0.35 * w.cos());
        let (d, n) = da.kc(p);
        let can = if p.y < dau.cam { KHE_THAN } else { 0.002 };
        l.diem[i] = if d < can { p + n * (can - d) } else { p };
    }
}
