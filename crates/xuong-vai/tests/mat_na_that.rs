//! VAI-2.6 trên dữ liệu THẬT: thân A + áo thật lấy qua `nap_kho` (bộ loại cứng không bao giờ xuất hiện), phân loại
//! → vừa dáng → 6 tư thế thật (DA-3.13, đẩy áo nhanh) → mặt nạ `thu_mat_na_an_nhieu` (giao 6 tư thế + nội suy) →
//! đo ảnh CPU trong DẢI CHẤM: 12 hướng chuẩn + độ cao −30°…+45° (4 phương vị), tại 6 tư thế đủ và tại điểm giữa
//! đường (không dùng lúc dựng mặt nạ). Độ dốc ≥ 60° chỉ GHI số. Chạy: `cargo test --offline -p xuong-vai
//! --release --test mat_na_that -- --ignored --nocapture`. Ảnh mặt nạ màu thật do XEM chụp.
#![allow(dead_code)]
mod chung_that;
mod chung_vua;
mod mat_na_px;

use chung_that::bo::ThanThat;
use chung_that::kho::KhoThat;
use chung_that::om::{OmChay, OmGoc};
use chung_that::buoc::{buoc_om_n, map_song_song, than_cuoi};
use chung_that::tu_the::khung_chuyen;
use chung_vua::mac;
use xuong_kieu::kieu::TuThe;
use xuong_vai::anh_da_lo::{do_da_lo_huong, HUONG};
use xuong_vai::kieu::{LoaiManh, LopDo, Manh, SoDoDaLo, ThamSoAn, TuTheAn, Vec3};
use xuong_vai::mat_na_an::{thu_mat_na_an, thu_mat_na_an_nhieu};
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{vua_dang_do, ThamSoVua};

const TIEU_CHI_PHAN_TRAM: f64 = 0.05;
/// Số khung chuyển nghỉ → tư thế (mượt như bo.rs).
const KHUNG: usize = 12;

fn huong_cao(e: f32) -> Vec<[f32; 3]> {
    [0.0f32, 90.0, 180.0, 270.0]
        .map(|az| { let (e, az) = (e.to_radians(), az.to_radians()); [e.cos() * az.sin(), -e.sin(), e.cos() * az.cos()] })
        .to_vec()
}

/// Đỉnh áo ở tư thế `den` (nội suy s ∈ (0, 1]) cho từng mảnh ôm, cùng thân LBS (khung cuối). Thân khung chung
/// mỗi khung + mảnh song song (`buoc_om_n`) — trùng bit với đẩy từng mảnh riêng.
fn tai_tu_the(t: &ThanThat, om: &[OmGoc], den: &TuThe, s: f32) -> (Vec<Vec3>, Vec<Vec<Vec3>>) {
    let than0 = mac(&t.nv);
    let mut oc: Vec<OmChay> = om.iter().map(|g| OmChay::moi(g, &than0)).collect();
    let dich = khung_chuyen(&t.nghi, den, (s * KHUNG as f32).round() as usize, KHUNG);
    buoc_om_n(t, &mut t.tk.clone(), &mut oc, &dich, KHUNG, 2);
    // Thân của khung cuối (như bản tuần tự cũ: tư thế khung KHUNG/KHUNG của đường nghỉ → dich).
    (than_cuoi(t, &khung_chuyen(&t.nghi, &dich, KHUNG, KHUNG)), oc.iter().map(|o| o.dinh.clone()).collect())
}

#[test]
#[ignore = "GLB thật + thân A: chạy --release -- --ignored --nocapture"]
fn than_a_ao_that_trong_dai_cham() {
    let t0 = std::time::Instant::now();
    let Some(t) = ThanThat::nap() else {
        // Cổng chạy --ignored để CHẤM thật: thiếu thân A là đỏ, không lặng lẽ xanh (lệ XUONG_CAN_FFMPEG của xuong-ve,
        // ngược chiều: muốn bỏ qua có chủ ý thì đặt XUONG_CHO_THIEU_THAN_A=1).
        assert!(std::env::var("XUONG_CHO_THIEU_THAN_A").is_ok_and(|v| v == "1"), "thiếu tệp nguồn thân A: VAI-2.6 chưa chấm được");
        println!("BỎ QUA: thiếu thân A (XUONG_CHO_THIEU_THAN_A=1)");
        return;
    };
    println!("nạp thân A + 6 tư thế: {:.1} s", t0.elapsed().as_secs_f32());
    let kho = KhoThat::mo();
    let than = mac(&t.nv);
    let (mut da_thu, mut truot) = (0, Vec::new());
    for ten in kho.ten() {
        let glb = kho.glb(&ten);
        if !["ao_thun", "jean_ao", "ao_quan_tam"].iter().any(|k| glb.contains(k)) {
            continue;
        }
        let Ok((mut bo, cao)) = kho.nap(&ten) else { continue };
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let (moi, _) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        let om: Vec<&Manh> = moi.manh.iter().filter(|m| m.loai == LoaiManh::Om && m.lop == LopDo::Ngoai).collect();
        if om.is_empty() {
            println!("{glb}: không có mảnh Om/Ngoai, bỏ qua");
            continue;
        }
        da_thu += 1;
        println!("{glb}: {} mảnh Om/Ngoai, bắt đầu 6 tư thế ({:.1} s)", om.len(), t0.elapsed().as_secs_f32());
        let goc: Vec<OmGoc> = om.iter().map(|m| OmGoc::moi(m, &than)).collect();
        // Đẩy áo MỘT lần cho mỗi (tư thế, mức s) — 6 × {1; 0,5}, song song; mức 1 dùng cho cả mặt nạ lẫn đo.
        let viec: Vec<(usize, f32)> = (0..t.tu_the.len()).flat_map(|k| [(k, 1.0f32), (k, 0.5)]).collect();
        let dung: Vec<(Vec<Vec3>, Vec<Vec<Vec3>>)> = map_song_song(&viec, |&(k, s)| tai_tu_the(&t, &goc, &t.tu_the[k].1, s));
        let tt: Vec<TuTheAn> = dung.iter().step_by(2).map(|(than_p, manh)| TuTheAn { than: than_p.clone(), manh: manh.clone() }).collect();
        println!("  đã dựng tư thế ({:.1} s)", t0.elapsed().as_secs_f32());
        let ts = ThamSoAn::default();
        let an = thu_mat_na_an_nhieu(&than, &om, &tt, &ts).expect("mặt nạ");
        let an_nghi = thu_mat_na_an(&than, &om, &ts).expect("mặt nạ nghỉ");
        let duoi = thu_mat_na_an(&than, &om, &ThamSoAn { le_mep: 0.0, ..ts }).expect("dưới áo");
        let dem = |v: &[bool]| v.iter().filter(|&&x| x).count();
        println!("{glb} / {ten}: {} mảnh áo; ẩn {} / {} tam giác (chỉ che ở nghỉ: {})", om.len(), dem(&an), an.len(), dem(&an_nghi));
        let (mut cham, mut ghi) = (SoDoDaLo::default(), SoDoDaLo::default());
        let (mut da_lon, mut thung_tt) = (0.0f64, Vec::new());
        let cong = |a: &mut SoDoDaLo, x: &SoDoDaLo| {
            a.vung_ao += x.vung_ao; a.da_lo += x.da_lo; a.thung += x.thung; a.thung_ngoai_ao += x.thung_ngoai_ao;
        };
        // Bộ hướng mỗi (tư thế, s): 0 = 12 hướng chuẩn, 1–6 = độ cao chấm, 7–10 = độ cao chỉ ghi số.
        let mut bo_huong: Vec<Vec<[f32; 3]>> = vec![HUONG.to_vec()];
        bo_huong.extend([45.0f32, 30.0, 15.0, 0.0, -15.0, -30.0, 60.0, 70.0, 80.0, 88.0].map(huong_cao));
        let anh: Vec<(usize, usize)> = (0..viec.len()).flat_map(|v| (0..bo_huong.len()).map(move |h| (v, h))).collect();
        let so: Vec<SoDoDaLo> = map_song_song(&anh, |&(v, h)| {
            let (tm, dinh) = &dung[v];
            let ao: Vec<(&[Vec3], &[[u32; 3]])> = dinh.iter().zip(&om).map(|(d, m)| (&d[..], &m.tam[..])).collect();
            do_da_lo_huong((tm, &t.nv.tam), &an, &duoi, &ao, 256, &bo_huong[h])
        });
        for (v, &(k, s)) in viec.iter().enumerate() {
            let x = &so[v * bo_huong.len()..(v + 1) * bo_huong.len()];
            let mut tt_cham = x[0];
            x[1..7].iter().for_each(|y| cong(&mut tt_cham, y));
            da_lon = da_lon.max(tt_cham.phan_tram_da_lo());
            thung_tt.push(format!("{}×{s}: {}", t.tu_the[k].0, tt_cham.thung));
            cong(&mut cham, &tt_cham);
            x[7..].iter().for_each(|y| cong(&mut ghi, y));
        }
        // Thủng DO MẶT NẠ = điểm ảnh thủng khi có mặt nạ mà KHÔNG thủng ở cùng toạ độ khi không ẩn gì (so tập).
        let dai: Vec<[f32; 3]> = bo_huong[..7].iter().flatten().copied().collect();
        let viec_px: Vec<(usize, usize)> = (0..viec.len()).flat_map(|v| (0..dai.len()).map(move |h| (v, h))).collect();
        let tap: Vec<(usize, usize, Vec<(usize, i64)>, Vec<(usize, i64)>)> = map_song_song(&viec_px, |&(v, h)| {
            let (tm, dinh) = &dung[v];
            let ao: Vec<(&[Vec3], &[[u32; 3]])> = dinh.iter().zip(&om).map(|(d, m)| (&d[..], &m.tam[..])).collect();
            let co = mat_na_px::thung_tap((tm, &t.nv.tam), &an, &ao, 256, dai[h]);
            let nen = mat_na_px::thung_tap((tm, &t.nv.tam), &[], &ao, 256, dai[h]);
            (v, h, co, nen)
        });
        let (mut tho_px, mut nen_px, mut do_mn, mut vi_du) = (0usize, 0usize, 0usize, None);
        for (v, h, co, nen) in &tap {
            tho_px += co.len();
            nen_px += nen.len();
            for &(px, id) in co {
                if nen.binary_search_by_key(&px, |x| x.0).is_err() {
                    do_mn += 1;
                } else if vi_du.is_none() {
                    vi_du = Some((t.tu_the[viec[*v].0].0.clone(), viec[*v].1, dai[*h], px % 256, px / 256, id));
                }
            }
        }
        println!("  THỦNG THEO TẬP PX: thô {tho_px}, nền (không ẩn) {nen_px}, do mặt nạ {do_mn}; ví dụ lỗi nền (tư thế, s, hướng nhìn, x, y, tam giác thân C): {vi_du:?}");
        if do_mn != 0 {
            truot.push(format!("{glb}: thủng do mặt nạ {do_mn} px"));
        }
        println!("  DẢI CHẤM: thủng {} px, da lộ lớn nhất/ảnh {da_lon:.4} % (vùng áo {} px); theo tư thế: {thung_tt:?}", cham.thung, cham.vung_ao);
        println!("  GHI SỐ (độ cao ≥ 60°, không chấm): thủng {} px, da lộ {:.4} %", ghi.thung, ghi.phan_tram_da_lo());
        // Đo hết mọi áo rồi mới kết luận (trước đây dừng ở áo trượt đầu tiên, áo sau không có số).
        if !(da_lon < TIEU_CHI_PHAN_TRAM) {
            truot.push(format!("{glb}: da lộ {da_lon:.4} % ≥ {TIEU_CHI_PHAN_TRAM} %"));
        }
    }
    assert!(da_thu > 0, "không có bộ áo thật nào để thử");
    assert!(truot.is_empty(), "trượt: {truot:?}");
}
