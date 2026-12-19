//! Thước da lộ (VAI-2.6) không được phụ thuộc chiều quấn tam giác áo của tệp (`mat_ngoai`). Tái hiện lỗi thước
//! đo trên áo thật (2026-12-12): áo vỏ dày (lớp trong pháp tuyến hướng vào thân, vd. `ao_quan_tam` 4055/8184 tam
//! giác một thành phần) → nhìn qua cổ/gấu thấy da trước LỚP TRONG của áo, bị đếm là "da trong vùng mặt ngoài áo".
//! Hình tổng hợp: thân trụ `gia::than_tru`, áo ống r + 5 mm (y 1,0–1,4), nhìn ngang và chéo ±45° vào cổ/gấu.
use xuong_vai::anh_da_lo::{do_da_lo_huong, HUONG};
use xuong_vai::gia::{self, R_THAN};
use xuong_vai::kieu::{SoDoDaLo, Vec3};
use xuong_vai::mat_ngoai::co_lat;

fn huong() -> Vec<[f32; 3]> {
    let mut h = HUONG.to_vec();
    for e in [45.0f32, -45.0, 30.0, -30.0] {
        for az in [0.0f32, 90.0, 180.0, 270.0] {
            let (e, az) = (e.to_radians(), az.to_radians());
            h.push([e.cos() * az.sin(), -e.sin(), e.cos() * az.cos()]);
        }
    }
    h
}

fn dao(tam: &[[u32; 3]]) -> Vec<[u32; 3]> {
    tam.iter().map(|&[a, b, c]| [a, c, b]).collect()
}

fn do_anh(ao: &[(&[Vec3], &[[u32; 3]])]) -> SoDoDaLo {
    let t = gia::than_tru();
    do_da_lo_huong((&t.dinh, &t.tam), &[], &[], ao, 192, &huong())
}

#[test]
fn dao_chieu_quan_ao_khong_doi_so_do() {
    let (d, t) = gia::ong(R_THAN + 0.005, R_THAN + 0.005, 1.0, 1.4, 32, 17);
    let (a, b) = (do_anh(&[(&d, &t)]), do_anh(&[(&d, &dao(&t))]));
    println!("đúng chiều {a:?}\nđảo chiều {b:?}");
    assert!(a.vung_ao > 0);
    assert_eq!(a, b, "đảo chiều quấn áo làm đổi số đo");
}

#[test]
fn ao_vo_day_lop_trong_khong_tinh_la_mat_ngoai() {
    // Vỏ dày: lớp ngoài r + 8 mm (pháp tuyến ra), lớp trong r + 5 mm (pháp tuyến VÀO thân, như vỏ kín).
    let (dn, tn) = gia::ong(R_THAN + 0.008, R_THAN + 0.008, 1.0, 1.4, 32, 17);
    let (dt, tt) = gia::ong(R_THAN + 0.005, R_THAN + 0.005, 1.0, 1.4, 32, 17);
    let tt = dao(&tt);
    let t = gia::than_tru();
    let lat = co_lat((&t.dinh, &t.tam), &[(&dn, &tn), (&dt, &tt)]);
    assert!(lat[0].iter().all(|&x| !x), "lớp ngoài bị coi là lật");
    assert!(lat[1].iter().all(|&x| x), "lớp trong không được nhận là lật");
    let vo = do_anh(&[(&dn, &tn), (&dt, &tt)]);
    let mot = do_anh(&[(&dn, &tn)]);
    println!("vỏ dày {vo:?}\nmột lớp {mot:?}");
    // Da nhìn qua khe cổ/gấu nằm trước lớp trong: không phải da trong vùng mặt ngoài áo.
    assert_eq!(mot.da_lo, 0, "một lớp đúng chiều phải 0 da lộ");
    assert_eq!(vo.da_lo, 0, "lớp trong của vỏ bị tính là mặt ngoài");
}

#[test]
fn ao_lun_trong_than_khong_lat() {
    // Áo lún 3 mm dưới da (ca `khong_mat_na_thi_do_thay_da_lo`): +n đi RA khỏi thân → không lật, da lộ vẫn đo được.
    let t = gia::than_tru();
    let (d, tm) = gia::ong(R_THAN - 0.003, R_THAN - 0.003, 1.0, 1.4, 32, 17);
    assert!(co_lat((&t.dinh, &t.tam), &[(&d, &tm)])[0].iter().all(|&x| !x));
    assert!(do_anh(&[(&d, &tm)]).phan_tram_da_lo() > 50.0);
}
