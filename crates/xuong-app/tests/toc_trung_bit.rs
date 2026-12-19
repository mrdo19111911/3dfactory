//! Trùng BIT (vị trí + pháp tuyến đỉnh tóc) giữa đường tóc sống MỚI (`TocSong`: ma trận da dùng lại, đoạn đầu đẩy chạy
//! trên luồng gọi, nhiều luồng) và đường CŨ ghép lại từ các hàm gốc (`MoPhongToc::gan_da/gan_phap`, `DayTocNhanh::day` một
//! luồng), mọi kiểu tóc của app, 150 khung Đi bộ (+ bước dt = 0 mỗi 5 khung như app khi khung nhanh hơn một bước).
//! Hai nhóm:
//! - Cùng vùng đẩy CŨ (không xương phụ): mới == cũ từng bit với MỌI kiểu tóc (tối ưu không đổi kết quả).
//! - Vùng đẩy MỚI (thêm xương phụ, sửa 1812d): kiểu tóc không tới gần phần đẩy đã đổi (cẳng tay, ≤ 7 cm) phải trùng bit;
//!   kiểu tới gần được phép đổi (in ra). Khoảng cách đo mỗi 10 khung.
use std::time::Duration;
use xuong_app::ghep::dong::lay_mau_tu_the;
use xuong_app::kieu::{Lenh, TangId};
use xuong_app::kieu_ghep::KhoClip;
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::{lbs, sang_hoat_anh, NhanVat, Vec3};
use xuong_toc::kieu::{DayTocNhanh, LuoiToc, ThanVung, DT_CHUAN, NGUON_TOC_DA_CHOT};
use xuong_toc::toc_khung::{TocSong, GIOI_HAN, TOI};
use xuong_toc::vung_than::{chon_theo_xuong, vung_than, xuong_vung, XUONG_TAY};

const SO_KHUNG: usize = 150;
/// Gần phần đẩy đã đổi hơn mức này (m) ⇒ có thể chạm vùng mới (tầm `TRAN` 4 cm + dư).
const GAN: f32 = 0.07;

/// `cac_vung` như trước 1812d (chỉ xương có tên VRM).
fn vung_cu(nv: &NhanVat) -> Vec<ThanVung> {
    let da = nv.da.as_ref().expect("da");
    let mut ra = vec![vung_than(&nv.dinh, &nv.tam, &chon_theo_xuong(&nv.tam, da, &xuong_vung(&nv.khung)))];
    for b in XUONG_TAY.iter().filter_map(|&t| nv.khung.vrm_xuong(t)) {
        let v = vung_than(&nv.dinh, &nv.tam, &chon_theo_xuong(&nv.tam, da, &[b as u32]));
        if !v.tam.is_empty() {
            ra.push(v);
        }
    }
    ra
}

/// Bộ đẩy dựng như `TocSong::moi` nhưng từ `vung`.
fn day_tu(vung: Vec<ThanVung>, nv: &NhanVat, r0: &[Vec3]) -> DayTocNhanh {
    let mut d = DayTocNhanh::moi_nhieu(vung, &nv.dinh, r0);
    d.gioi_han_buoc = GIOI_HAN;
    d
}

fn bit(v: &[Vec3]) -> Vec<u32> {
    v.iter().flat_map(|p| p.to_array().map(f32::to_bits)).collect()
}

/// Đỉnh thân (chỉ số gốc) của các phần đẩy mà vùng mới khác vùng cũ: cả phần đổi (viên nang bao, đánh số tam giác, lọc
/// cận) chứ không riêng tam giác thêm.
fn dinh_moi(moi: &[ThanVung], cu: &[ThanVung]) -> Vec<usize> {
    let mut ra: Vec<usize> = moi.iter().zip(cu).filter(|(m, c)| m != c).flat_map(|(m, _)| m.goc.iter().map(|&i| i as usize)).collect();
    ra.sort_unstable();
    ra.dedup();
    ra
}

#[test]
#[ignore = "cần Antonia + tóc thật (~1 phút)"]
fn toc_song_moi_trung_bit_cu_di_bo() {
    let goc = xuong_app::ghep::goc_du_an();
    let tep = xuong_nguon::doc_ncm::tep_mac_dinh(&goc);
    if !tep.exists() {
        println!("BỎ QUA: không có thân Antonia {}", tep.display());
        return;
    }
    let mut u = UngDungXuong::moi_ghep(xuong_app::ghep::nguon_tu_tep(&tep).expect("nạp Antonia"), None);
    let tep_id = |t: &str| t.rsplit('/').next().unwrap_or(t).trim_end_matches(".glb").to_string();
    let mut ids: Vec<(String, Option<&str>)> = NGUON_TOC_DA_CHOT.iter().map(|n| (tep_id(n.tep), Some(n.tep))).collect();
    ids.extend(xuong_toc::goi::MAC_DINH.iter().map(|(m, _)| (m.to_string(), None)));
    let (mut cu_id, mut sai) = (None::<String>, Vec::new());
    for (id, t) in &ids {
        if let Some(t) = t.filter(|t| !goc.join(t).exists()) {
            println!("BỎ QUA {id}: không có tệp {t}");
            continue;
        }
        u.xu_ly(&[Lenh::ChonToc { cu: cu_id.replace(id.clone()), moi: Some(id.clone()) }]);
        assert!(u.cho_tinh_xong(Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
        let Some((toc, nv)) = u.kho.get(&TangId::Toc).and_then(|k| k.du_lieu.toc_tho.clone()) else {
            println!("BỎ QUA {id}: tầng Toc không có lưới thô");
            continue;
        };
        let nghi_phap = u.kho[&TangId::Toc].luoi[0].phap.clone();
        let tc = xuong_toc::nguon_toc::them_xuong(LuoiToc::clone(&toc), &nv, &[]).expect("them_xuong");
        let moi = TocSong::moi(&tc.luoi, &tc.ket_qua, &nv).expect("TocSong::moi");
        assert_eq!(nghi_phap.len(), moi.ra().len(), "{id}: pháp tuyến nghỉ lệch số đỉnh");
        let r0 = moi.ra().to_vec();
        let vc = vung_cu(&nv);
        let gan_moi = dinh_moi(&xuong_toc::vung_than::cac_vung(&nv.dinh, &nv.tam, nv.da.as_ref().unwrap(), &nv.khung), &vc);
        // A = mới (vùng mới), A2 = mới với vùng cũ, B = đường cũ ghép tay (vùng cũ, một luồng).
        let (mut a, mut a2) = (moi.clone(), moi.clone());
        a2.day = day_tu(vc.clone(), &nv, &r0);
        let (mut mp, mut day_b) = (moi.mp.clone(), day_tu(vc, &nv, &r0));
        day_b.so_luong = 1;
        let mut kho = xuong_app::ghep::dong_clip::KhoClipDong::moi(None);
        let cd = kho.chuyen_dong("di_bo", &nv).expect("clip di_bo");
        let (ha, dai) = (sang_hoat_anh(&nv, &cd), cd.so_khung as f32 / cd.fps.max(1e-6));
        let (mut than, mut rb, mut nb, mut na, mut na2) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let (mut khac_a, mut khac_a2, mut gan) = (0usize, 0usize, f32::INFINITY);
        for f in 0..SO_KHUNG {
            let tt = lay_mau_tu_the(&nv, Some(&ha), (f as f32 * DT_CHUAN) % dai);
            lbs(&nv, &tt, &mut than);
            if f == 0 {
                (a.dat_lai(&tt), a2.dat_lai(&tt));
                mp.dat_than(&tt);
                mp.dat_lai();
            }
            for dt in if f % 5 == 4 { vec![DT_CHUAN, 0.0] } else { vec![DT_CHUAN] } {
                for s in [&mut a, &mut a2] {
                    s.dat_than(&tt);
                    s.lo_xo(dt);
                    s.gan_da();
                    s.day_toi(&than);
                }
                mp.dat_than(&tt);
                mp.buoc(dt);
                mp.gan_da(&tc.luoi.dinh, &tc.ket_qua.da, &mut rb);
                day_b.day(&mut rb, &than, TOI);
            }
            a.phap(&nghi_phap, &mut na);
            a2.phap(&nghi_phap, &mut na2);
            mp.gan_phap(&nghi_phap, &tc.ket_qua.da, &mut nb);
            khac_a2 += (bit(a2.ra()) != bit(&rb) || bit(&na2) != bit(&nb)) as usize;
            khac_a += (bit(a.ra()) != bit(&rb) || bit(&na) != bit(&nb)) as usize;
            for &i in gan_moi.iter().filter(|_| f % 10 == 0) {
                gan = rb.iter().map(|p| p.distance(than[i])).fold(gan, f32::min);
            }
        }
        let cham = gan <= GAN;
        println!("{id:44} vùng cũ: {khac_a2:3} khung khác | vùng mới: {khac_a:3} khung khác; gần phần đổi {:.1} cm ⇒ {}", gan * 100.0, if cham { "có thể chạm (được đổi)" } else { "không chạm (phải trùng)" });
        if khac_a2 > 0 || (!cham && khac_a > 0) {
            sai.push(id.clone());
        }
    }
    assert!(sai.is_empty(), "không trùng bit: {sai:?}");
}
