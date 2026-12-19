//! Ảnh sợi sinh bằng code (một bản đồ chung cho mọi kiểu sinh): 8 cột × cao, mỗi cột một loại lọn.
//! RGB = sắc độ xám từng sợi (sRGB), A = độ trong. Phần trong suốt mang màu trung bình nên lọc/mipmap không ra viền.

use crate::sinh_kieu::Ngau;
use crate::toc_the_kieu::{anh_tu_tep, AnhToc};
use std::sync::OnceLock;
use xuong_kieu::kieu::AnhRgba8;

const CANH: usize = 1024;
const SO_O: usize = 8;

/// Ô (cột) của bản đồ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum O {
    Day(u8),
    Vua(u8),
    Thua,
    /// Mũ chân tóc: đặc, mép dưới (v = 1) tan thành sợi.
    Mu,
    /// Vòng búi: đặc suốt chiều dọc, chỉ mềm hai mép bên.
    Vong,
}

impl O {
    pub fn theo_loai(loai: u32, ng: &mut Ngau) -> O {
        match loai {
            0 => O::Day((ng.so() * 3.0) as u8),
            1 => O::Vua((ng.so() * 2.0) as u8),
            _ => O::Thua,
        }
    }
    fn cot(self) -> usize {
        match self {
            O::Day(i) => i as usize,
            O::Vua(i) => 3 + i as usize,
            O::Thua => 5,
            O::Mu => 6,
            O::Vong => 7,
        }
    }
}

/// Khoảng u của ô (chừa lề 3 điểm ảnh hai bên).
pub fn o_u(o: O) -> (f32, f32) {
    let (r, le) = (1.0 / SO_O as f32, 3.0 / CANH as f32);
    let a = o.cot() as f32 * r;
    (a + le, a + r - le)
}

/// Một loại sợi: số sợi, độ phủ ngang (nửa bề rộng 0..1), ngọn bắt đầu rụng từ v này, chân bắt đầu từ v này.
struct Kieu {
    so: usize,
    phu: f32,
    rung: f32,
    chan: f32,
}

fn kieu_o(o: O) -> Kieu {
    match o {
        O::Day(i) => Kieu { so: 230, phu: 0.86, rung: 0.72 + 0.05 * i as f32, chan: 0.03 },
        O::Vua(_) => Kieu { so: 95, phu: 0.92, rung: 0.6, chan: 0.06 },
        O::Thua => Kieu { so: 26, phu: 0.95, rung: 0.5, chan: 0.1 },
        O::Mu => Kieu { so: 560, phu: 1.08, rung: 0.92, chan: 0.0 },
        O::Vong => Kieu { so: 320, phu: 0.93, rung: 2.0, chan: 0.0 },
    }
}

/// Ảnh sợi chung (dựng một lần cho cả tiến trình, vài chục ms). `mau_goc` để trống: nơi gọi đặt theo kiểu.
pub fn anh_soi() -> &'static AnhToc {
    static ANH: OnceLock<AnhToc> = OnceLock::new();
    ANH.get_or_init(|| {
        let mut dl = vec![0u8; CANH * CANH * 4];
        for o in [O::Day(0), O::Day(1), O::Day(2), O::Vua(0), O::Vua(1), O::Thua, O::Mu, O::Vong] {
            ve_o(&mut dl, o);
        }
        anh_tu_tep(AnhRgba8 { rong: CANH as u32, cao: CANH as u32, dl, srgb: true })
    })
}

/// Vẽ từng sợi của một ô: đường gần thẳng, lượn nhẹ, chồng lên nhau theo phép "trên đè dưới".
fn ve_o(dl: &mut [u8], o: O) {
    let (k, rong) = (kieu_o(o), CANH / SO_O);
    let mut ng = Ngau(0x70C + o.cot() as u64 * 7919);
    let (mut mau, mut a) = (vec![0.0f32; rong * CANH], vec![0.0f32; rong * CANH]);
    let nua = rong as f32 * 0.5;
    // sợi cạnh nhau dính thành tép cùng sắc độ: nhìn xa vẫn thấy lọn, không thành mảng đều
    let tep: [f32; 12] = std::array::from_fn(|_| 0.62 + 0.38 * ng.so());
    for _ in 0..k.so {
        // dồn về giữa một chút để hai mép thưa dần
        let x = ng.hai();
        let x0 = x * (0.75 + 0.25 * x.abs()) * k.phu;
        let sang = (0.42 + 0.58 * ng.so().powf(0.8)) * tep[((x0 * 0.5 + 0.5) * 11.0).clamp(0.0, 11.0) as usize];
        let (be, duc) = (0.55 + 0.75 * ng.so(), 0.75 + 0.25 * ng.so());
        let (lech, pha, tan) = (0.07 * ng.hai(), 6.28 * ng.so(), 1.5 + 3.0 * ng.so());
        let mep = x0.abs();
        let v0 = k.chan * ng.so();
        let v1 = k.rung + (1.02 - k.rung) * (1.0 - ng.so() * (0.35 + 0.65 * mep));
        for y in 0..CANH {
            let v = (y as f32 + 0.5) / CANH as f32;
            if v < v0 || (v > v1 && k.rung < 1.5) {
                continue;
            }
            let duoi = if k.rung < 1.5 { ((v1 - v) / 0.06).min(1.0) } else { 1.0 };
            let dau = ((v - v0) / 0.02 + 0.2).min(1.0);
            let xs = nua + nua * (x0 + lech * (v - 0.4) * v + 0.012 * (v * tan + pha).sin());
            let (r, al) = (be * (0.5 + 0.5 * duoi) + 0.35, duc * duoi * dau);
            let (tu, den) = ((xs - r - 0.5).floor().max(0.0) as usize, ((xs + r + 0.5).ceil().max(0.0) as usize).min(rong));
            for px in tu..den {
                let d = (px as f32 + 0.5 - xs).abs();
                let c = al * (r + 0.5 - d).clamp(0.0, 1.0);
                let i = y * rong + px;
                mau[i] += (sang - mau[i]) * if a[i] > 0.0 { c } else { 1.0 };
                a[i] += (1.0 - a[i]) * c;
            }
        }
    }
    let cot0 = o.cot() * rong;
    for y in 0..CANH {
        let v = (y as f32 + 0.5) / CANH as f32;
        let nen = 0.82 + 0.18 * (v * 5.0).min(1.0); // chân tóc hơi tối
        for x in 0..rong {
            let i = y * rong + x;
            // lõi ô đặc: phần nền dưới sợi, tối hơn sợi (khe giữa các sợi)
            let g = (mau[i] * nen * 255.0).round().clamp(0.0, 255.0) as u8;
            let q = (y * CANH + cot0 + x) * 4;
            dl[q..q + 4].copy_from_slice(&[g, g, g, (a[i] * 255.0).round() as u8]);
        }
    }
}
