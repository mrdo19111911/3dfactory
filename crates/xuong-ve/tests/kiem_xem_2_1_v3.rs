//! KIỂM ĐỘC LẬP XEM-2.1 vòng 3: `ve_ngoai` với nhiều ứng dụng sống lâu xen kẽ (A/B/A, A/B/C…), vượt số kho tối đa,
//! nhiều luồng. Không lặp kiem_xem_2_1*.rs.
mod kiem_chung;
use kiem_chung::*;
use std::sync::{Arc, Barrier, Mutex, MutexGuard};
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{thong_ke_ve_ngoai, SO_KHO_VE_NGOAI_TOI_DA};
use xuong_ve::thiet_bi::so_loi_gpu;

/// ĐỢT 10: `ve_ngoai` giữ MỘT bộ kho dùng chung cả tiến trình, trần `SO_KHO_VE_NGOAI_TOI_DA` (8). Ba test trong file này chạy
/// song song trong cùng tiến trình nên tranh trần đó (test "vượt số kho" tạo 12 ứng dụng làm thu hồi kho của test khác).
/// Khoá tuần tự: mỗi test giữ khoá suốt thời gian chạy. Đây là lỗi thiết kế TEST, không phải lỗi `ngoai_man.rs`.
fn tuan_tu() -> MutexGuard<'static, ()> {
    static KHOA: Mutex<()> = Mutex::new(());
    KHOA.lock().unwrap_or_else(|e| e.into_inner())
}

fn app(i: usize) -> Dong {
    let c = (i % 7) as f32 / 7.0;
    let mut d = Dong::moi(tam(0.2 + 0.02 * i as f32, false), (Vec3::splat(-0.5), Vec3::splat(0.5)), move |_| VatLieu::Don([1.0 - c, c, 0.3]));
    d.den = vec![Den { huong: -Vec3::Z, mau: [1.0; 3], cuong_do: 1.5, bong: false, diem: None, ..Den::default() }];
    d
}

fn may() -> MayQuay {
    let mut m = MayQuay::default();
    m.ti_le = 1.5;
    m.vua_khung((Vec3::splat(-0.5), Vec3::splat(0.5)));
    m
}

/// Một khung của ve_ngoai (tách riêng để mỗi lời gọi cùng địa chỉ ứng dụng).
fn ve(d: &mut Dong) -> Result<AnhRgba8, String> {
    xuong_ve::ngoai_man::ve_ngoai(d, 96, 64, &may(), 0.0)
}

#[test]
fn xen_ke_a_b_a_va_nhieu_ung_dung_song_lau_khong_bao_gio_ra_anh_sai() {
    let _khoa = tuan_tu();
    if !co_gpu() {
        return;
    }
    // 5 ứng dụng (< 8 kho), xen kẽ 6 vòng theo nhiều thứ tự: ảnh mỗi lần == ảnh chuẩn của riêng ứng dụng đó
    let mut apps: Vec<Dong> = (0..5).map(app).collect();
    let chuan: Vec<AnhRgba8> = apps.iter_mut().map(|a| ve(a).unwrap()).collect();
    let thu_tu: [&[usize]; 4] = [&[0, 1, 0, 1, 0], &[0, 1, 2, 3, 4], &[4, 3, 2, 1, 0, 0, 4], &[2, 0, 4, 1, 3, 2, 0]];
    let mut sai = 0;
    for _ in 0..6 {
        for t in thu_tu {
            for &i in t {
                let a = ve(&mut apps[i]).unwrap_or_else(|e| panic!("ứng dụng {i} nhận Err khi chưa vượt số kho: {e}"));
                if lech(&a, &chuan[i], 0).0 != 0 {
                    sai += 1;
                }
            }
        }
    }
    let (n_kho, n_luoi, _) = thong_ke_ve_ngoai();
    println!("[2.1 v3] A/B/A + 5 ứng dụng xen kẽ 6 vòng: {sai} ảnh sai; ve_ngoai đang giữ {n_kho} kho, {n_luoi} lưới");
    assert_eq!(sai, 0);
    assert!(apps.iter().all(|a| a.vat.len() == 1));
    // các ảnh khác nhau thật (kiểm test không rỗng): màu/kích thước khác nhau
    assert!((1..5).all(|i| lech(&chuan[0], &chuan[i], 0).0 > 0));
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn vuot_so_kho_toi_da_ung_dung_bi_bo_nhan_err_hoac_dung_khong_bao_gio_sai_im_lang() {
    let _khoa = tuan_tu();
    if !co_gpu() {
        return;
    }
    let n = SO_KHO_VE_NGOAI_TOI_DA + 4;
    let mut apps: Vec<Dong> = (0..n).map(|i| app(10 + i)).collect();
    let chuan: Vec<AnhRgba8> = apps.iter_mut().map(|a| ve(a).unwrap()).collect();
    let (mut ok, mut err, mut sai) = (0, 0, 0);
    for _ in 0..4 {
        for i in 0..n {
            match ve(&mut apps[i]) {
                Ok(a) if lech(&a, &chuan[i], 0).0 == 0 => ok += 1,
                Ok(_) => sai += 1,
                Err(e) => {
                    assert!(e.contains("kho") || e.contains("lưới"), "Err không rõ nghĩa: {e}");
                    err += 1;
                }
            }
        }
    }
    println!("[2.1 v3] {n} ứng dụng (> {SO_KHO_VE_NGOAI_TOI_DA} kho) xen kẽ tuần tự: {ok} đúng, {err} Err rõ ràng, {sai} ảnh sai im lặng");
    assert_eq!(sai, 0, "ảnh sai không kèm lỗi");
    // ứng dụng nhận Err phải tự phục hồi được khi tải lại lưới (ứng dụng mới cùng cấu hình)
    if err > 0 {
        let mut moi = app(10);
        assert!(ve(&mut moi).is_ok());
    }
}

#[test]
fn hai_luong_moi_luong_mot_ung_dung_xen_ke_deu_dung() {
    let _khoa = tuan_tu();
    if !co_gpu() {
        return;
    }
    let bar = Arc::new(Barrier::new(2));
    let hs: Vec<_> = (0..2)
        .map(|k| {
            let bar = bar.clone();
            std::thread::spawn(move || {
                let mut a = app(30 + k * 3);
                let chuan = ve(&mut a).unwrap();
                bar.wait();
                (0..40).filter(|_| lech(&ve(&mut a).unwrap(), &chuan, 0).0 != 0).count()
            })
        })
        .collect();
    let sai: Vec<usize> = hs.into_iter().map(|h| h.join().unwrap()).collect();
    println!("[2.1 v3] 2 luồng × 40 lần: ảnh sai {sai:?}");
    assert_eq!(sai, vec![0, 0]);
}
