//! Giữ THỨ TỰ LỚP ÁO (2026-12-16): vừa dáng đẩy từng mảnh ra khỏi thân một cách độc lập nên mọi lớp dồn về cùng một
//! khoảng hở rồi chui qua nhau (ca rô dưới váy đen), và chỉ đẩy ĐỈNH nên da chọc qua giữa mặt vải to.
//! Luật chung (không theo tên bộ, tên mảnh):
//! 1. `suy_thu_tu` đọc thứ tự trong/ngoài của từng cặp mảnh ở lưới CHƯA vừa dáng: lớp đồ (`LopDo`) khác nhau thì theo lớp,
//!    cùng lớp thì bỏ phiếu bằng tia theo pháp tuyến thân (gặp mảnh kia phía trong hay phía ngoài).
//! 2. `xep_lop` đi từ trong ra ngoài; mỗi mảnh phải nằm ngoài thân và mọi lớp trong của nó một khe, kiểm CẢ HAI chiều: đỉnh
//!    của mảnh với mặt lớp trong, và đỉnh lớp trong (kể cả thân) với mặt của mảnh. Thiếu bao nhiêu dời ra bấy nhiêu, lan êm
//!    sang láng giềng. Mảnh Cứng không bị làm méo.
//! 3. `be_day::giu_day`: hai mặt của cùng một mảnh (mặt ngoài, mặt lót) không chui qua nhau.
//! 4. `da_theo_lop`: da của lớp ngoài lấy theo lớp trong ngay dưới nó, nên khi cử động các lớp đi cùng nhau.
//! Tia chỉ nhận mặt quay ra cùng phía (không nhầm sang ống quần bên kia hay mặt kia của ngón tay). Thứ tự cố định → lặp lại
//! bit. Đỉnh trùng chỗ phải hàn trước khi gọi `xep_lop` (`han_trung`), không thì đường may hở.

use crate::be_day::{giu_day, tim_cap, Cap};
use crate::chuyen_trong_so::{gop_theo_xuong, ra_da};
use crate::kieu::{LoaiManh, LopDo, Manh, TruongKc, Vec3};
use crate::tia_ao::TiaAo;
use crate::vua_dang_tron::KeDinh;
use xuong_kieu::lbs::phap_tuyen;
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};

/// Tầm tia tìm lớp kề (m).
const TAM_TIA: f32 = 0.05;
/// Lớp ngoài lún dưới lớp trong tới mức này (m) vẫn được kéo ra.
const LUN: f32 = 0.03;
/// Khe giữa hai lớp áo và khe tối thiểu giữa mặt vải với da (m).
pub(crate) const KHE_LOP: f32 = 0.003;
const KHE_DA: f32 = 0.002;
/// Cos góc tối thiểu giữa tia với hướng ra của mặt vải (cùng phía) và với pháp tuyến hình học của mặt: mặt nghiêng hơn thế
/// là nắp bịt cắt ngang tay, ngón tay hay đùi ở miệng ống, không phải vải phủ, dời ra chỉ làm mép thành gai.
const CUNG_PHIA: f32 = 0.5;
/// Tia đi quá `GAN` (m) chỉ còn giá trị khi khoảng cách tới thân đổi theo ít nhất nửa đoạn đã đi: đi xuyên một ngón tay sang
/// vải của ngón kề thì khoảng cách gần như không đổi.
const GAN: f32 = 0.005;
/// Số vòng kiểm–dời tối đa và số lượt lan êm mỗi vòng.
const VONG: usize = 8;
const LAN: usize = 4;
/// Trong các đỉnh có da hoặc áo ngay dưới (trong `TAM_TIA`), ≥ tỉ lệ này nằm trên lớp áo khác → mảnh khoác ngoài: vừa
/// dáng chỉ nở, không bóp về sát da.
const KHOAC: f32 = 0.5;
/// Da theo lớp trong: trọn vẹn khi cách ≤ `DA_GAN`, hết hẳn từ `DA_XA` (m).
const DA_GAN: f32 = 0.015;
const DA_XA: f32 = 0.05;

/// Thứ tự lớp của một bộ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThuTuLop {
    /// `trong[i]` = các mảnh nằm dưới mảnh i.
    pub trong: Vec<Vec<usize>>,
    /// Thứ tự xử lý, trong → ngoài.
    pub thu_tu: Vec<usize>,
    /// Mảnh khoác ngoài (xem `KHOAC`).
    pub khoac: Vec<bool>,
    /// Hai mặt của từng mảnh có bề dày (`be_day`).
    pub(crate) cap: Vec<Vec<Cap>>,
}

/// Một mặt vải để dò tia, kèm hướng ra (pháp tuyến thân) tại từng đỉnh.
pub(crate) struct Mat<'a> {
    tia: TiaAo<'a>,
    dinh: &'a [Vec3],
    tam: &'a [[u32; 3]],
    huong: &'a [Vec3],
}

impl<'a> Mat<'a> {
    pub(crate) fn moi(dinh: &'a [Vec3], tam: &'a [[u32; 3]], huong: &'a [Vec3]) -> Mat<'a> {
        Mat { tia: TiaAo::dung(dinh, tam), dinh, tam, huong }
    }

    /// Giao của p + x·n, x ∈ [a, b] với các mặt quay ra cùng phía với n.
    pub(crate) fn giao(&self, p: Vec3, n: Vec3, a: f32, b: f32, mut f: impl FnMut(f32, &[u32; 3], [f32; 3])) {
        self.tia.giao(p, n, a, b, |x, t, w| {
            let t = &self.tam[t as usize];
            let [a, b, c] = t.map(|v| self.dinh[v as usize]);
            let phu = (b - a).cross(c - a).normalize_or_zero().dot(n).abs() > CUNG_PHIA;
            if phu && t.iter().map(|&v| self.huong[v as usize]).sum::<Vec3>().normalize_or_zero().dot(n) > CUNG_PHIA {
                f(x, t, w);
            }
        });
    }
}

fn bac(l: LopDo) -> u8 {
    match l {
        LopDo::Trong => 0,
        LopDo::Ngoai | LopDo::Giay => 1,
        LopDo::PhuKien => 2,
    }
}

/// Hướng ra (pháp tuyến thân) tại từng đỉnh.
fn huong_ra(dinh: &[Vec3], kc: &dyn TruongKc) -> Vec<Vec3> {
    dinh.iter().map(|&p| kc.kc(p).1).collect()
}

/// Suy thứ tự lớp từ vị trí hiện có của các mảnh (gọi TRƯỚC khi vừa dáng, hoặc trên bộ đã xếp lớp đúng).
pub fn suy_thu_tu(manh: &[Manh], kc: &dyn TruongKc) -> ThuTuLop {
    let n = manh.len();
    let do_kc: Vec<Vec<(f32, Vec3)>> = manh.iter().map(|m| m.dinh.iter().map(|&p| kc.kc(p)).collect()).collect();
    let huong: Vec<Vec<Vec3>> = do_kc.iter().map(|k| k.iter().map(|x| x.1).collect()).collect();
    let mat: Vec<Mat> = manh.iter().zip(&huong).map(|(m, h)| Mat::moi(&m.dinh, &m.tam, h)).collect();
    // thay[i][j] = mỗi đỉnh của i: (có mặt j phía trong, có mặt j phía ngoài).
    let cs: Vec<usize> = (0..n).collect();
    let thay: Vec<Vec<Vec<(bool, bool)>>> = song_song(&cs, |&i| {
        (0..n).map(|j| if i == j { vec![] } else {
            manh[i].dinh.iter().zip(&huong[i]).map(|(&p, &h)| {
                let mut r = (false, false);
                mat[j].giao(p, h, -TAM_TIA, TAM_TIA, |x, _, _| if x < 0.0 { r.0 = true } else { r.1 = true });
                r
            }).collect()
        }).collect()
    });
    let tren = |i: usize, j: usize| thay[i][j].iter().map(|r| r.0 as i32 - r.1 as i32).sum::<i32>();
    let ngoai = |i: usize, j: usize| match bac(manh[i].lop).cmp(&bac(manh[j].lop)) {
        std::cmp::Ordering::Equal => tren(i, j) > tren(j, i),
        o => o.is_gt(),
    };
    let trong: Vec<Vec<usize>> = (0..n).map(|i| (0..n).filter(|&j| j != i && ngoai(i, j)).collect()).collect();
    let khoac = (0..n).map(|i| {
        let (mut tren_ao, mut tren_da) = (0, 0);
        for (v, k) in do_kc[i].iter().enumerate() {
            if trong[i].iter().any(|&j| thay[i][j][v].0) {
                tren_ao += 1;
            } else if k.0 <= TAM_TIA {
                tren_da += 1;
            }
        }
        tren_ao as f32 > KHOAC * (tren_ao + tren_da) as f32
    }).collect();
    let (mut con, mut thu_tu) = (cs, Vec::with_capacity(n));
    // Lấy dần mảnh còn ít lớp trong chưa xử lý nhất (vòng luẩn quẩn A trên B trên C trên A vẫn dừng được).
    while let Some(k) = (0..con.len()).min_by_key(|&k| (trong[con[k]].iter().filter(|j| con.contains(j)).count(), con[k])) {
        thu_tu.push(con.remove(k));
    }
    let cap = (0..n).map(|i| tim_cap(&manh[i].dinh, &huong[i], &mat[i])).collect();
    ThuTuLop { trong, thu_tu, khoac, cap }
}

/// Chạy `f` trên từng phần tử, mỗi phần tử một luồng, giữ thứ tự kết quả.
fn song_song<T: Sync, R: Send>(ds: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    std::thread::scope(|s| {
        let viec: Vec<_> = ds.iter().map(|x| s.spawn(|| f(x))).collect();
        viec.into_iter().map(|v| v.join().expect("luồng xếp lớp")).collect()
    })
}

/// Dời các mảnh (đỉnh đã hàn, đã vừa dáng) để mảnh ngoài nằm ngoài thân `(dinh, tam)` và các lớp trong của nó.
pub fn xep_lop(manh: &mut [Manh], tt: &ThuTuLop, than: (&[Vec3], &[[u32; 3]]), kc: &dyn TruongKc) {
    let mut pt = Vec::new();
    phap_tuyen(than.0, than.1, &mut pt);
    let mut huong: Vec<Vec<Vec3>> = manh.iter().map(|m| huong_ra(&m.dinh, kc)).collect();
    for &i in &tt.thu_tu {
        if manh[i].loai == LoaiManh::Cung || manh[i].tam.is_empty() {
            continue;
        }
        let mut dinh = std::mem::take(&mut manh[i].dinh);
        let lop: Vec<Mat> = tt.trong[i].iter().map(|&j| Mat::moi(&manh[j].dinh, &manh[j].tam, &huong[j])).collect();
        let (lo, hi) = dinh.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(a, b), p| (a.min(*p), b.max(*p)));
        let gan = |p: &Vec3| p.cmpge(lo - LUN).all() && p.cmple(hi + LUN).all();
        // Điểm phải nằm DƯỚI mặt của mảnh: đỉnh thân và đỉnh lớp trong gần nó, kèm hướng ra và khe.
        let mut duoi: Vec<(Vec3, Vec3, f32)> = than.0.iter().zip(&pt).filter(|(p, _)| gan(p)).map(|(p, n)| (*p, *n, KHE_DA)).collect();
        for &j in &tt.trong[i] {
            duoi.extend(manh[j].dinh.iter().zip(&huong[j]).filter(|(p, _)| gan(p)).map(|(p, n)| (*p, *n, KHE_LOP)));
        }
        keo_ra(&mut dinh, &manh[i].tam, &huong[i], &lop, &duoi, kc);
        giu_day(&tt.cap[i], &mut dinh, &huong[i]);
        manh[i].dinh = dinh;
        huong[i] = huong_ra(&manh[i].dinh, kc);
    }
}

/// Vòng kiểm–dời của một mảnh: mỗi chỗ thiếu khe đòi các đỉnh liên quan dời dọc tia đã phát hiện nó (đòi hỏi lớn nhất
/// thắng). Tổng độ dời mỗi đỉnh ≤ `LUN`: chỗ kẹt không gỡ được thì dừng, không thổi phồng.
fn keo_ra(dinh: &mut [Vec3], tam: &[[u32; 3]], huong: &[Vec3], lop: &[Mat], duoi: &[(Vec3, Vec3, f32)], kc: &dyn TruongKc) {
    let ke = KeDinh::moi(dinh.len(), tam);
    let goc = dinh.to_vec();
    let that = |p: Vec3, n: Vec3, x: f32| x.abs() <= GAN || (kc.kc(p + x * n).0 - kc.kc(p).0) / x >= 0.5;
    let lon = |a: &mut Vec3, b: Vec3| if b.length_squared() > a.length_squared() { *a = b };
    for _ in 0..VONG {
        let mut can = vec![Vec3::ZERO; dinh.len()];
        for ((p, n), c) in dinh.iter().zip(huong).zip(&mut can) {
            lop.iter().for_each(|l| l.giao(*p, *n, -KHE_LOP, LUN, |x, _, _| if that(*p, *n, x) { lon(c, (x + KHE_LOP) * *n) }));
        }
        let mat = Mat::moi(dinh, tam, huong);
        for &(q, n, khe) in duoi {
            mat.giao(q, n, -LUN, khe, |x, t, w| {
                if !that(q, n, x) {
                    return;
                }
                let w2: f32 = w.iter().map(|a| a * a).sum();
                for (v, a) in t.iter().zip(w) {
                    lon(&mut can[*v as usize], (khe - x) * a / w2 * n);
                }
            });
        }
        if can.iter().all(|c| c.length_squared() < 1e-8) {
            break;
        }
        let doi = can.clone();
        for _ in 0..LAN {
            let cu = can.clone();
            for (v, c) in can.iter_mut().enumerate() {
                let lg = ke.cua(v);
                *c = doi[v];
                lon(c, lg.iter().map(|&u| cu[u as usize]).sum::<Vec3>() / lg.len().max(1) as f32);
            }
        }
        for ((p, g), c) in dinh.iter_mut().zip(&goc).zip(&can) {
            *p = *g + (*p + *c - *g).clamp_length_max(LUN);
        }
    }
}

/// Trộn da của mảnh ngoài về da của lớp trong gần nhất ngay dưới nó (mọi mảnh đã có da chuyển từ thân).
pub fn da_theo_lop(manh: &mut [Manh], tt: &ThuTuLop) {
    for &i in &tt.thu_tu {
        let lop: Vec<(&Manh, KcLuoi)> =
            tt.trong[i].iter().map(|&j| &manh[j]).filter(|m| m.da.is_some() && !m.tam.is_empty()).map(|m| (m, KcLuoi::moi(&m.dinh, &m.tam))).collect();
        let Some(da) = manh[i].da.as_ref().filter(|_| manh[i].loai != LoaiManh::Cung && !lop.is_empty()) else { continue };
        let hang: Vec<Vec<(u32, f32)>> = manh[i].dinh.iter().enumerate().map(|(v, &p)| {
            let goc = |k: f32| da.hang(v).0.iter().zip(da.hang(v).1).map(move |(&x, &w)| (x, k * w));
            let (d, m, t) = lop.iter().map(|(m, kc)| {
                let (q, t) = kc.diem_gan(p);
                (p.distance(q), *m, m.tam[t as usize])
            }).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            let k = ((DA_XA - d) / (DA_XA - DA_GAN)).clamp(0.0, 1.0);
            let w = diem_gan_tam_giac(p, m.dinh[t[0] as usize], m.dinh[t[1] as usize], m.dinh[t[2] as usize]).1.to_array();
            let da_trong = m.da.as_ref().unwrap();
            let mut h: Vec<(u32, f32)> = goc(1.0 - k).collect();
            for (&u, a) in t.iter().zip(w) {
                let (xs, ws) = da_trong.hang(u as usize);
                h.extend(xs.iter().zip(ws).map(|(&x, &b)| (x, k * a * b)));
            }
            gop_theo_xuong(h)
        }).collect();
        manh[i].da = Some(ra_da(&hang));
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    struct Tru;
    impl TruongKc for Tru {
        fn kc(&self, p: Vec3) -> (f32, Vec3) {
            let r = Vec3::new(p.x, 0.0, p.z);
            (r.length() - 0.1, r.normalize_or_zero())
        }
    }

    /// Ống tròn bán kính `r`, `n` cạnh, cao 0,4 m chia `h` tầng.
    fn ong(r: f32, n: u32, h: u32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let dinh = (0..=h).flat_map(|y| (0..n).map(move |k| {
            let (s, c) = (k as f32 * std::f32::consts::TAU / n as f32).sin_cos();
            Vec3::new(r * c, 0.4 * y as f32 / h as f32, r * s)
        })).collect();
        let tam = (0..h).flat_map(|y| (0..n).flat_map(move |k| {
            let (a, b) = (y * n + k, y * n + (k + 1) % n);
            [[a, a + n, b], [b, a + n, b + n]]
        })).collect();
        (dinh, tam)
    }

    fn manh(r: f32, n: u32, h: u32) -> Manh {
        let (dinh, tam) = ong(r, n, h);
        Manh { loai: LoaiManh::Om, lop: LopDo::Ngoai, dinh, tam, ..Default::default() }
    }

    /// Hai ống lồng nhau ở lưới gốc; vừa dáng ép cả hai về sát trụ, ống trong lưới thô (cạnh cắt vào trụ). Xếp lại: thân
    /// không chọc qua ống trong, ống ngoài nằm ngoài ống trong ở mọi chỗ.
    #[test]
    fn ong_ngoai_van_o_ngoai() {
        let than = ong(0.1, 64, 40);
        let tt = suy_thu_tu(&[manh(0.14, 60, 20), manh(0.12, 12, 4)], &Tru);
        assert_eq!((tt.thu_tu.clone(), tt.trong.clone(), tt.khoac.clone()), (vec![1, 0], vec![vec![1], vec![]], vec![true, false]));
        let mut bo = [manh(0.102, 60, 20), manh(0.102, 12, 4)];
        xep_lop(&mut bo, &tt, (&than.0, &than.1), &Tru);
        // Bán kính từng ống theo tia ngang.
        let bk = |m: &Manh, g: f32, y: f32| {
            let n = Vec3::new(g.cos(), 0.0, g.sin());
            let mut r = 0.0f32;
            TiaAo::dung(&m.dinh, &m.tam).giao(Vec3::new(0.0, y, 0.0), n, 0.0, 0.3, |x, _, _| r = r.max(x));
            r
        };
        for k in 0..200 {
            let (g, y) = (k as f32 * 0.1, 0.02 + 0.0018 * k as f32);
            let (ngoai, trong) = (bk(&bo[0], g, y), bk(&bo[1], g, y));
            assert!(trong > 0.1 && ngoai > trong + 0.001, "góc {g}, cao {y}: trong {trong}, ngoài {ngoai}");
        }
    }
}
