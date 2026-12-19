//! Chạy NHIỀU bộ cùng lúc qua ĐÚNG đường ống một bộ (VAI-3.6): phân loại → vừa dáng → da/ghim → 6 tư thế (mảnh
//! ôm `OM_CHUYEN + OM_LANG` khung đẩy áo, mảnh rộng `RONG_CHUYEN + RONG_LANG` khung XPBD) → đo (`KcHop` trên thân
//! tư thế) → `SoBo::chot` (cùng ngưỡng). Tối ưu 2026-12-12: chuẩn bị song song theo bộ/mảnh; 6 tư thế song song;
//! trong một tư thế, thân khung / `KcLuoi` / `KcHop` dựng MỘT lần cho mọi mảnh mọi bộ. Các mảnh độc lập → số đo trùng
//! bit với chạy từng bộ tuần tự. Panic lúc chuẩn bị một bộ → bộ đó trượt "panic: …" (như `chay_bo_bao_ve`).
//! Mảnh CỨNG (`cung`): đặt cứng lên thân tư thế cuối, đo cùng thước/ngưỡng, gộp vào số của bộ (đứng sau ôm, rộng).

use super::bo::{gop_tu_the, ThanThat};
use super::buoc::{buoc_om, buoc_rong, loi_panic, map_song_song, than_cuoi};
use super::cung::{do_cung, CungGoc};
use super::om::{OmChay, OmGoc};
use super::rong::{RongChay, RongGoc};
use super::{SoBo, SoManh};
use crate::chung_vua::mac;
use std::panic::{catch_unwind, AssertUnwindSafe};
use xuong_kieu::kieu::TuThe;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::kieu::{BoDo, LoaiManh, Manh, ThamSoAn, ThanMac};
use xuong_vai::mat_na_an::thu_mat_na_an;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::kiem_dau_vao::loc_manh_hong;
use xuong_vai::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua};

/// Một bộ đầu vào: bộ đã nạp (qua `nap_kho`), tên GLB, cao người mặc gốc.
pub struct VaoBo {
    pub bo: BoDo,
    pub glb: String,
    pub cao: Option<f32>,
}

/// Mảnh đã dựng của một bộ (da, đẩy áo nghỉ, vải đã lắng) + mặt nạ ẩn nghỉ.
struct Goc<'a> {
    om: Vec<OmGoc<'a>>,
    rong: Vec<RongGoc<'a>>,
    cung: Vec<CungGoc<'a>>,
    an: Vec<bool>,
}

/// Chạy mọi bộ; trả `SoBo` theo thứ tự đầu vào (đã `chot`).
pub fn chay_nhieu(t: &ThanThat, vao: Vec<VaoBo>) -> Vec<SoBo> {
    let than = mac(&t.nv);
    // 1. Phân loại + vừa dáng, mỗi bộ một luồng.
    let (mut kq, moi): (Vec<SoBo>, Vec<Option<BoDo>>) = std::thread::scope(|s| {
        let tay: Vec<_> = vao.into_iter().map(|v| { let than = &than; s.spawn(move || vua_bo(t, than, v)) }).collect();
        tay.into_iter().map(|h| h.join().expect("vừa bộ")).unzip()
    });
    // 2. Dựng mảnh (da, đẩy áo nghỉ, vải lắng) + mặt nạ ẩn, mỗi bộ một luồng (mảnh rộng song song trong bộ).
    let goc: Vec<Option<Goc>> = std::thread::scope(|s| {
        let tay: Vec<_> = moi.iter().map(|m| { let than = &than; s.spawn(move || m.as_ref().map(|m| catch_unwind(AssertUnwindSafe(|| dung_goc(than, m))))) }).collect();
        tay.into_iter().map(|h| h.join().expect("dựng mảnh")).collect::<Vec<_>>()
    })
    .into_iter()
    .zip(kq.iter_mut())
    .map(|(g, k)| match g {
        Some(Ok((g, loi))) => {
            k.ly_do.extend(loi);
            Some(g)
        }
        Some(Err(e)) => {
            *k = SoBo { ten: k.ten.clone(), glb: k.glb.clone(), ly_do: vec![format!("panic: {}", loi_panic(e))], ..Default::default() };
            None
        }
        None => None,
    })
    .collect();
    // 3. Sáu tư thế song song; mỗi tư thế: số đo theo bộ (mảnh ôm theo thứ tự rồi mảnh rộng).
    let tt: Vec<Vec<Vec<(String, SoManh)>>> = map_song_song(&t.tu_the, |(ten, den)| mot_tu_the(t, &than, &goc, &kq, ten, den));
    // 4. Gộp theo đúng thứ tự tư thế như chạy tuần tự.
    for (i, k) in kq.iter_mut().enumerate().filter(|(i, _)| goc[*i].is_some()) {
        let (mut ms, mut h) = (0.0f64, 0u64);
        let nc = goc[i].as_ref().map_or(0, |g| g.cung.len());
        for (ti, (ten, _)) in t.tu_the.iter().enumerate() {
            gop_tu_the(k, ten, ti == 0, &tt[ti][i], &mut ms, &mut h);
            let so = &tt[ti][i];
            k.cung_do.extend(so[so.len() - nc..].iter().map(|(m, s)| (ten.clone(), m.clone(), s.clone())));
        }
        k.ms_khung = ms / t.tu_the.len().max(1) as f64;
        k.bam = h;
        k.chot();
    }
    kq
}

/// Phân loại + vừa dáng một bộ; panic → `SoBo` trượt "panic: …", không có bộ vừa.
fn vua_bo(t: &ThanThat, than: &ThanMac, v: VaoBo) -> (SoBo, Option<BoDo>) {
    let (ten, glb) = (v.bo.ten.clone(), v.glb.clone());
    catch_unwind(AssertUnwindSafe(|| {
        let mut bo = v.bo;
        phan_loai_bo(&mut bo, than, &t.kc, &[]);
        // Kiểm đầu vào (một chỗ duy nhất): mảnh ôm không nằm trên thân bị loại + báo, không vừa dáng/mô phỏng.
        let manh_tong = bo.manh.len();
        let (bo, manh_hong) = loc_manh_hong(&bo, &t.kc, ti_le_cao(than, v.cao));
        let (moi, _) = vua_dang_do(&bo, than, &t.kc, &ThamSoVua { cao_nguon: v.cao, ..Default::default() });
        let dem = |l: LoaiManh| moi.manh.iter().filter(|m| m.loai == l).count();
        let kq = SoBo { ten: ten.clone(), glb: glb.clone(), om: dem(LoaiManh::Om), rong: dem(LoaiManh::Rong), cung: dem(LoaiManh::Cung), manh_tong, manh_hong, ..Default::default() };
        (kq, Some(moi))
    }))
    .unwrap_or_else(|e| (SoBo { ten, glb, ly_do: vec![format!("panic: {}", loi_panic(e))], ..Default::default() }, None))
}

/// Dựng mảnh của một bộ đã vừa; trả kèm lý do lỗi không chết (mặt nạ ẩn).
fn dung_goc<'a>(than: &ThanMac, moi: &'a BoDo) -> (Goc<'a>, Vec<String>) {
    let loai = |l: LoaiManh| moi.manh.iter().filter(move |m| m.loai == l).collect::<Vec<&Manh>>();
    let (om, rong) = (loai(LoaiManh::Om), loai(LoaiManh::Rong));
    let mut loi = Vec::new();
    let an = if om.is_empty() {
        Vec::new()
    } else {
        thu_mat_na_an(than, &om, &ThamSoAn::default()).unwrap_or_else(|e| { loi.push(format!("mặt nạ ẩn: {e}")); Vec::new() })
    };
    let om = om.iter().map(|m| OmGoc::moi(m, than)).collect();
    let rong = map_song_song(&rong, |m| RongGoc::moi(m, than));
    let cung = loai(LoaiManh::Cung);
    let cung = if cung.is_empty() {
        Vec::new()
    } else {
        let kc = KcLuoi::moi(than.dinh, than.tam);
        cung.into_iter().map(|m| CungGoc::moi(m, than, &kc)).collect()
    };
    (Goc { om, rong, cung, an }, loi)
}

/// Một tư thế cho mọi bộ: mô phỏng chung thân rồi đo; trả số đo theo bộ (rỗng với bộ hỏng; mảnh cứng đứng cuối).
/// `kq` chỉ để lấy tên bộ khi in, `ten` = tên tư thế.
fn mot_tu_the(t: &ThanThat, than: &ThanMac, goc: &[Option<Goc>], kq: &[SoBo], ten: &str, den: &TuThe) -> Vec<Vec<(String, SoManh)>> {
    let (mut oc, mut chu_om, mut rc, mut chu_rong) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (i, g) in goc.iter().enumerate() {
        let Some(g) = g else { continue };
        g.om.iter().for_each(|x| (oc.push(OmChay::moi(x, than)), chu_om.push(i)).1);
        g.rong.iter().for_each(|x| (rc.push(RongChay::moi(x)), chu_rong.push(i)).1);
    }
    buoc_om(t, &mut t.tk.clone(), &mut oc, den);
    buoc_rong(t, &mut rc, den);
    let fin = than_cuoi(t, den);
    let nv = &t.nv;
    let tp = ThanMac { dinh: &fin, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().expect("da"), moc: &[] };
    let kch = KcHop::moi(&fin, &nv.tam, 1e-6);
    let viec: Vec<(&OmChay, usize)> = oc.iter().zip(chu_om.iter().copied()).collect();
    let so_om = map_song_song(&viec, |(o, i)| o.do_cuoi(&tp, &kch, &goc[*i].as_ref().expect("bộ").an));
    let mut ra: Vec<Vec<(String, SoManh)>> = vec![Vec::new(); goc.len()];
    for ((o, s), &i) in oc.iter().zip(so_om).zip(&chu_om) {
        ra[i].push((o.g.m.ten.clone(), s));
    }
    for (r, &i) in rc.iter().zip(&chu_rong) {
        ra[i].push((r.g.m.ten.clone(), r.do_cuoi(&kch)));
    }
    // Mảnh cứng: đẩy theo `KcLuoi` của thân tư thế (đường sản phẩm), đo bằng `KcHop` độc lập.
    let viec: Vec<(&CungGoc, usize)> = goc.iter().enumerate().filter_map(|(i, g)| g.as_ref().map(|g| g.cung.iter().map(move |c| (c, i)))).flatten().collect();
    if !viec.is_empty() {
        let kcl = KcLuoi::moi(&fin, &nv.tam);
        let so = map_song_song(&viec, |(c, i)| do_cung(c, &tp, &kcl, &kch, &goc[*i].as_ref().expect("bộ").an, &format!("{ten} {}", kq[*i].ten)));
        for ((c, i), s) in viec.iter().zip(so) {
            ra[*i].push((c.m.ten.clone(), s));
        }
    }
    ra
}
