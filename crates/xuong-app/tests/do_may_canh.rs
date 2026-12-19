//! Đồ may sẵn trên dữ liệu giả: áo và thân đổi cùng khung khi kéo thanh; mặc, cởi, đổi bộ trả lại đủ da; hợp mặt nạ
//! nhiều món; bỏ da ẩn và nâng người khi xuất. Cặp tệp thật trong `do_mac/` đọc bằng bộ đọc GLB của app.
mod do_may_chung;
use do_may_chung::*;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use xuong_app::canh::DuLieuCanh;
use xuong_app::ghep::mat_mi::PhanMat;
use xuong_app::ghep::mau_ao::MauAo;
use xuong_app::ghep::vai_glb::DocGlbApp;
use xuong_app::ghep::{xuat, xuat_mat};
use xuong_app::kieu::{KetQuaTang, Lenh, LuoiVe, TangId};
use xuong_app::kieu_ghep::{CheDa, NguonGhep};
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::gia::nhan_vat_gia;
use xuong_kieu::kieu::{Anh, AnhRgba8, Da, MoTaVatLieu, NhomLuoi, Vec2, Vec3};
use xuong_vai::do_may::{tam_da, DoMay};
use xuong_vai::kieu::{BoDo, LoaiManh, Manh};
use xuong_ve::kieu::UngDung;

/// App giả mặc được "ao" (đỉnh thân 30..90, che 40..80, đế 1 cm) và "ung" (90..150, che 60..140, đế 3 cm).
fn app(may: bool, cham: Duration) -> UngDungXuong {
    let nv = nhan_vat_gia(12, 25);
    let mon = |d, a, de| do_gia(&nv.dinh, nv.da.as_ref().unwrap(), d, a, de);
    let mon = BTreeMap::from([("ao".to_string(), mon(30..90, 40..80, 0.01)), ("ung".to_string(), mon(90..150, 60..140, 0.03))]);
    let mut n = NguonGhep::gia();
    n.vai = Box::new(KhoMayGia { mon, than_goc: nv.dinh.clone(), cham, may });
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.du_an.do_lot.mac = false;
    assert!(u.cho_tinh_xong(Duration::from_secs(30)), "{:?}", u.nhat_ky.xem());
    u
}

fn mac(u: &mut UngDungXuong, bv: &mut GhiLai, id: &str, mac: bool) {
    u.xu_ly(&[Lenh::MacDo { id: id.into(), mac }]);
    assert!(u.cho_tinh_xong(Duration::from_secs(30)), "{:?}", u.nhat_ky.xem());
    (0..2).for_each(|_| drop(u.khung(1.0 / 60.0, bv)));
}

/// Kéo một thanh trong lúc mặc "ao": (lệch xa nhất áo – thân trên cảnh, số dáng khác nhau đã hiện).
fn keo(may: bool) -> (f32, usize) {
    let (mut u, mut bv) = (app(may, Duration::from_millis(30)), GhiLai::default());
    mac(&mut u, &mut bv, "ao", true);
    u.xu_ly(&[Lenh::BatDauKeo]);
    let (mut xa, mut dang, mut cu) = (0.0f32, 0, Vec3::ZERO);
    for k in 0..200 {
        u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "dai_tay".into(), cu: None, moi: Some(0.8 + k as f32 / 500.0) }]);
        drop(u.khung(1.0 / 60.0, &mut bv));
        let (than, ao) = (&bv.vat(&u.canh, 0).0, &bv.vat(&u.canh, 1).0);
        xa = ao.iter().zip(&than[30..]).fold(xa, |m, (a, t)| m.max((*a - Vec3::Z * 0.01).distance(*t)));
        dang += (than[35] != cu) as usize;
        cu = than[35];
        std::thread::sleep(Duration::from_millis(2));
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
    (xa, dang)
}

#[test]
fn keo_thanh_ao_va_than_doi_cung_khung() {
    let (xa, dang) = keo(true);
    assert!(xa < 1e-5 && dang > 5, "áo lệch thân {xa} m, {dang} dáng");
    let (xa, _) = keo(false);
    assert!(xa > 1e-3, "kho chậm không phải đồ may: áo phải tới sau thân, không thì phép thử trên vô nghĩa ({xa} m)");
}

#[test]
fn mac_nhieu_mon_lay_hop_mat_na() {
    let (mut u, mut bv) = (app(true, Duration::ZERO), GhiLai::default());
    let che = |u: &UngDungXuong| u.kho[&TangId::Vai].du_lieu.che_da.clone();
    let an = |c: &CheDa| c.da_an.iter().enumerate().filter(|a| *a.1).map(|a| a.0).collect::<Vec<_>>();
    assert!(che(&u).is_none());
    mac(&mut u, &mut bv, "ao", true);
    let mot = che(&u).unwrap();
    assert_eq!((an(&mot), mot.mon.len()), ((40..80).collect(), 1));
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "phinh".into(), cu: None, moi: Some(0.5) }]);
    assert!(u.cho_tinh_xong(Duration::from_secs(30)));
    assert!(Arc::ptr_eq(&mot, &che(&u).unwrap()), "kéo thanh không tính lại mặt nạ");
    mac(&mut u, &mut bv, "ung", true);
    let hai = che(&u).unwrap();
    assert_eq!((an(&hai), hai.mon.len()), ((40..140).collect(), 2));
    mac(&mut u, &mut bv, "ao", false);
    assert_eq!(an(&che(&u).unwrap()), (60..140).collect::<Vec<_>>());
    mac(&mut u, &mut bv, "ung", false);
    assert!(che(&u).is_none());
}

/// Kết quả tầng Vai: một tam giác áo có ảnh vải, che các đỉnh thân `an`.
fn ao(the_he: u64, n: usize, an: std::ops::Range<usize>) -> KetQuaTang {
    let anh = Anh::Tho(AnhRgba8 { rong: 2, cao: 2, dl: vec![200; 16], srgb: true });
    let manh = Manh { dinh: vec![Vec3::ZERO, Vec3::X, Vec3::Y], tam: vec![[0, 1, 2]], uv: vec![Vec2::ZERO; 3], vat_lieu: Some(0), ..Default::default() };
    let luoi = LuoiVe { vi_tri: manh.dinh.clone(), phap: vec![Vec3::Z; 3], uv: Some(manh.uv.clone()), tam: manh.tam.clone(), dong: false };
    let bo = BoDo { manh: vec![manh], vat_lieu: vec![MoTaVatLieu { anh_mau: Some(0), ..Default::default() }], anh: vec![anh].into(), ..Default::default() };
    let mut k = KetQuaTang { tang: Some(TangId::Vai), the_he, luoi: vec![luoi], ..Default::default() };
    k.du_lieu.mau_ao = vec![Some(Arc::new(MauAo::tu_bo(&Arc::new(bo))))];
    k.du_lieu.che_da = Some(Arc::new(CheDa { da_an: (0..n).map(|i| an.contains(&i)).collect(), ..Default::default() }));
    k
}

#[test]
fn mac_coi_doi_bo_tra_du_da() {
    let nv = nhan_vat_gia(12, 25);
    let n = nv.dinh.len();
    let mut p = PhanMat::default();
    (p.uv, p.tam[0]) = (vec![Vec2::ZERO; n], nv.tam.clone());
    let p = Arc::new(p);
    let than = |the_he, x: f32| {
        let vi_tri: Vec<Vec3> = nv.dinh.iter().map(|q| *q + Vec3::X * x).collect();
        let l = LuoiVe { vi_tri, phap: vec![Vec3::Z; n], uv: None, tam: nv.tam.clone(), dong: true };
        let mut k = KetQuaTang { tang: Some(TangId::GanDa), the_he, luoi: vec![l], ..Default::default() };
        k.du_lieu.phan_mat = Some(p.clone());
        k
    };
    let con = |an: std::ops::Range<usize>| tam_da(&nv.tam, &(0..n).map(|i| an.contains(&i)).collect::<Vec<_>>());
    let (mut c, mut bv) = (DuLieuCanh::default(), GhiLai::default());
    c.cap_nhat(&[&than(1, 0.0)], &mut bv);
    assert_eq!(bv.vat(&c, 0).1, nv.tam);
    for (g, an) in [(2, 40..120), (3, 100..200)] {
        // áo chưa đủ ảnh thì chưa lên cảnh: da giữ như cũ; áo lên khung nào, da ẩn đúng khung đó
        let truoc = bv.vat(&c, 0).1.clone();
        let mot = ao(g, n, an.clone());
        c.cap_nhat(&[&mot], &mut bv);
        while c.cho_anh() {
            assert_eq!(bv.vat(&c, 0).1, truoc);
            std::thread::sleep(Duration::from_millis(1));
            c.cap_nhat(&[], &mut bv);
        }
        assert_eq!(c.the_he_tang(TangId::Vai), Some(g));
        assert_eq!(bv.vat(&c, 0).1, con(an.clone()));
        // kéo thanh: thân mới vẫn ẩn da, chỉ ghi đỉnh
        let so = bv.so_tai;
        c.cap_nhat(&[&than(g, g as f32)], &mut bv);
        assert_eq!((bv.vat(&c, 0), so), (&(than(g, g as f32).luoi[0].vi_tri.clone(), con(an)), bv.so_tai));
    }
    c.cap_nhat(&[&KetQuaTang { tang: Some(TangId::Vai), the_he: 4, ..Default::default() }], &mut bv);
    assert_eq!((bv.vat(&c, 0).1.clone(), c.canh().vat.len(), bv.luoi.len()), (nv.tam.clone(), 1, 1), "cởi: đủ da, không sót áo");
}

#[test]
fn xuat_bo_da_an_va_nang_nguoi() {
    let goc = nhan_vat_gia(12, 25);
    let (n, giua) = (goc.dinh.len() as u32, goc.tam.len() as u32 / 2);
    let mut nv = goc.clone();
    // hai nhóm thân + một nhóm "áo" có đỉnh nằm ngoài mặt nạ
    nv.dinh.extend([Vec3::ZERO, Vec3::X, Vec3::Y]);
    nv.tam.push([n, n + 1, n + 2]);
    nv.nhom = [0..giua, giua..2 * giua, 2 * giua..nv.tam.len() as u32].map(|tam| NhomLuoi { tam, ..Default::default() }).to_vec();
    let an: Vec<bool> = (0..n).map(|i| i < n / 2 + 20).collect();
    xuat_mat::an_da(&mut nv, &an);
    let cua = |i: usize| nv.tam[nv.nhom[i].tam.start as usize..nv.nhom[i].tam.end as usize].to_vec();
    assert_eq!(cua(0), tam_da(&goc.tam[..giua as usize], &an));
    assert_eq!(cua(1), tam_da(&goc.tam[giua as usize..2 * giua as usize], &an));
    assert_eq!(cua(2).last(), Some(&[n, n + 1, n + 2]), "áo không bị bỏ");
    assert!(nv.tam.len() < goc.tam.len() && nv.tam.iter().all(|t| t.iter().any(|&i| !an.get(i as usize).copied().unwrap_or(false))));
    assert_eq!(nv.nhom[2].tam.end as usize, nv.tam.len());

    let mut cao = goc.clone();
    xuat::nang(&mut cao, 0.02);
    assert!(cao.dinh.iter().zip(&goc.dinh).all(|(a, b)| (*a - *b - Vec3::Y * 0.02).length() < 1e-6));
    for (a, b) in cao.khung.xuong.iter().zip(&goc.khung.xuong) {
        assert!((a.nghi.w_axis - b.nghi.w_axis).truncate().distance(Vec3::Y * 0.02) < 1e-6, "{}", a.ten);
    }
}

/// `do_mac/*.glb` + `.gan` đọc bằng `xuong-glb`: đúng số mảnh, đủ uv, màu; giày ôm theo chân chứ không cứng.
#[test]
fn hai_cap_tep_that_doc_bang_xuong_glb() {
    let kho = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../do_mac");
    let n = 36_030;
    let da = Da { con_tro: (0..=n).collect(), xuong: vec![0; n as usize], trong_so: vec![1.0; n as usize] };
    for (id, so_manh, so_dinh, an, de) in [("bo_cong_so", 5, 20_145, 4_783, 23.0), ("do_chien", 12, 9_135, 7_938, 17.9)] {
        let m = DoMay::mo(&kho, id, &DocGlbApp, &da).expect(id);
        let manh = &m.bo.manh;
        assert_eq!((manh.len(), manh.iter().map(|m| m.dinh.len()).sum::<usize>()), (so_manh, so_dinh), "{id}");
        assert_eq!(m.gan.da_an.iter().filter(|a| **a).count(), an, "{id}: số đỉnh da ẩn");
        assert!((m.gan.de_giay * 1000.0 - de).abs() < 0.1, "{id}: đế {} m", m.gan.de_giay);
        assert!(manh.iter().all(|x| x.uv.len() == x.dinh.len() && x.vat_lieu.is_some_and(|v| (v as usize) < m.bo.vat_lieu.len())), "{id}");
        assert!(!m.bo.anh.is_empty() && m.bo.vat_lieu.iter().any(|v| v.anh_mau.is_some()), "{id}: thiếu ảnh vải");
        let san = manh.iter().flat_map(|x| &x.dinh).map(|p| p.y).fold(f32::MAX, f32::min);
        // đế đo từ lòng bàn chân trần, mà chân trần Antonia cao hơn y = 0 chừng 2,2 mm
        assert!((san + m.gan.de_giay).abs() < 3e-3, "{id}: đáy đế ở y = {san}");
        // giày = mảnh có đỉnh sát đáy đế
        for x in manh.iter().filter(|x| x.dinh.iter().any(|p| p.y < san + 0.002)) {
            println!("{id}: giày {:?} {:?}", x.ten, x.loai);
            assert_eq!(x.loai, LoaiManh::Om, "{id}: giày {:?}", x.ten);
        }
        assert_eq!(manh.iter().filter(|x| x.loai == LoaiManh::Rong).count(), (id == "bo_cong_so") as usize, "{id}: chỉ áo khoác là mảnh rộng");
    }
}
