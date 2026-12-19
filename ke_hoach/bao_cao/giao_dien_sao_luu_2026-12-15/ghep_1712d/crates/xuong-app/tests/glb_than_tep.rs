//! Nhân vật mở từ tệp do app xuất phải dùng như Antonia trong app: thân VRM mặc đồ đúng chỗ, tệp mặc sẵn một bộ thì đổi và
//! cởi được, xuất lại không to ra. Mọi bài đều `--ignored`, chấm bằng số; tệp xuất nằm ở `target/tmp/glb_than_tep/`.
//! Chạy: `cargo test --offline --profile thu -p xuong-app --test glb_than_tep -- --ignored --nocapture --test-threads=1`.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;
use xuong_app::ghep::{goc_du_an, nguon_glb::nguon_tu_glb};
use xuong_app::kieu::{Lenh, TangId};
use xuong_app::ung_dung::UngDungXuong;
use xuong_app::ung_dung_xem::dong_bo_du_an;
use xuong_bang::kieu::DangXuat;
use xuong_glb::kieu::{doc_tep, KetQuaDoc};
use xuong_kieu::kieu::Vec3;

const HAN: Duration = Duration::from_secs(900);
const BO: [&str; 2] = ["bo_cong_so", "do_chien"];

fn chay(u: &mut UngDungXuong, l: &[Lenh]) {
    u.xu_ly(l);
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
}

fn app(n: xuong_app::kieu_ghep::NguonGhep, ra: &str) -> UngDungXuong {
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.thu_muc_xuat = Some(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("glb_than_tep").join(ra));
    chay(&mut u, &[]);
    u
}

/// Antonia đội tóc; `keo` = thêm ngực, eo, đùi dài và cao 1,80 m.
fn antonia(ra: &str, keo: bool) -> UngDungXuong {
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc_du_an())).expect("nạp Antonia");
    let mut u = app(n, ra);
    let toc = u.xem.chon_toc.kieu[0].id.clone();
    chay(&mut u, &[Lenh::ChonToc { cu: None, moi: Some(toc) }]);
    if keo {
        let thanh = |t: &str| Lenh::DatThanh { tang: TangId::Than, ten: t.into(), cu: None, moi: Some(0.8) };
        let k = 1.80 / u.xem.tao_than.cao_goc_m;
        chay(&mut u, &[thanh("Breast big"), thanh("Waist narrow"), thanh("MR dai dui L"), thanh("MR dai dui R"), Lenh::DatCoNguoi { cu: 1.0, moi: k }]);
        assert_eq!(u.du_an.than.len(), 4, "thanh có thật: {:?}", u.nhat_ky.xem());
    }
    u
}

fn mo(tep: &Path, ra: &str) -> UngDungXuong {
    app(nguon_tu_glb(tep, &goc_du_an()).expect("mở lại"), ra)
}

fn mac(id: &str, mac: bool) -> Lenh {
    Lenh::MacDo { id: id.into(), mac }
}

/// Mỗi nhóm của tệp: (tên vật liệu, số tam giác, màu).
fn nhom(k: &KetQuaDoc) -> Vec<(String, usize, [f32; 4])> {
    k.nhan_vat.nhom.iter().map(|g| (k.vat_lieu[g.vat_lieu as usize].ten.clone(), g.tam.len(), k.vat_lieu[g.vat_lieu as usize].mau_goc)).collect()
}

/// Đồ lót được app tính lại trên thân đọc từ tệp (chia lại hệ số phóng, làm tròn f32): vài đỉnh lệch tới ~0,15 mm.
const LOT_MM: f32 = 0.5;

/// Lệch lớn nhất (mm) trên các đỉnh `chon`; khác số đỉnh → vô cùng.
fn lech_neu(a: &[Vec3], b: &[Vec3], chon: impl Fn(usize) -> bool) -> f32 {
    if a.len() != b.len() {
        return f32::INFINITY;
    }
    a.iter().zip(b).enumerate().filter(|(i, _)| chon(*i)).map(|(_, (p, q))| p.distance(*q)).fold(0.0, f32::max) * 1e3
}

fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    lech_neu(a, b, |_| true)
}

/// Đỉnh thuộc nhóm đồ lót (vật liệu `vai`).
fn dinh_lot(k: &KetQuaDoc) -> Vec<bool> {
    let mut la = vec![false; k.nhan_vat.dinh.len()];
    for g in k.nhan_vat.nhom.iter().filter(|g| k.vat_lieu[g.vat_lieu as usize].ten == "vai") {
        k.nhan_vat.tam[g.tam.start as usize..g.tam.end as usize].iter().flatten().for_each(|&i| la[i as usize] = true);
    }
    la
}

/// So hai tệp xuất: cùng nhóm, vật liệu, ảnh, tam giác; đỉnh lệch ≤ `moc` mm (đồ lót ≤ max(`moc`, `LOT_MM`)); cỡ tệp
/// lệch ≤ 0,5%. Trả lỗi (rỗng = đạt).
fn so(ten: &str, a: &Path, b: &Path, moc: f32) -> Vec<String> {
    let (ka, kb) = (doc_tep(a).expect("đọc"), doc_tep(b).expect("đọc"));
    let co = |p: &Path| std::fs::metadata(p).expect("cỡ tệp").len() as f64;
    let (da, db, lot) = (&ka.nhan_vat.dinh, &kb.nhan_vat.dinh, dinh_lot(&kb));
    let (mm, mm_lot) = (lech_neu(da, db, |i| !lot[i]), lech_neu(da, db, |i| lot[i]));
    let pt = (co(a) / co(b) - 1.0) * 100.0;
    let dem = |k: &KetQuaDoc| (k.nhan_vat.dinh.len(), k.nhan_vat.tam.len(), k.nhan_vat.nhom.len(), k.vat_lieu.len(), k.anh.len());
    println!(
        "KQ {ten}: (đỉnh, tam giác, nhóm, vật liệu, ảnh) {:?} / mong {:?}; đỉnh lệch {mm:.4} mm (đồ lót {mm_lot:.4}); cỡ tệp {pt:+.2}%",
        dem(&ka),
        dem(&kb)
    );
    let mut xau = Vec::new();
    let mut kiem = |dat: bool, gi: &str| if !dat { xau.push(format!("{ten}: {gi}")) };
    kiem(dem(&ka) == dem(&kb), "số đỉnh/tam giác/nhóm/vật liệu/ảnh khác");
    kiem(nhom(&ka) == nhom(&kb), "nhóm hoặc màu khác");
    kiem(ka.nhan_vat.tam == kb.nhan_vat.tam, "tam giác khác");
    kiem(mm <= moc, "đỉnh lệch");
    kiem(mm_lot <= moc.max(LOT_MM), "đồ lót lệch");
    kiem(pt.abs() <= 0.5, "cỡ tệp");
    xau
}

/// Đỉnh thân và đỉnh đồ ĐANG HIỆN (cùng luật với `khung`: đồ chỉ tạo dáng khi có clip hoặc xoay tay).
fn dang_hien(u: &UngDungXuong) -> (Vec<Vec3>, Vec<Vec3>) {
    let mut moi: BTreeMap<_, _> = [TangId::Dong, TangId::Vai].into_iter().map(|t| (t, u.kho[&t].clone())).collect();
    u.tao_dang_toc_vai(&mut moi);
    let than = u.kho[&TangId::GanDa].du_lieu.dinh_gan.as_ref().expect("đỉnh thân").to_vec();
    (than, moi[&TangId::Vai].luoi.iter().flat_map(|l| l.vi_tri.clone()).collect())
}

/// Lỗi 1: thân VRM (tư thế nghỉ chữ T) mặc đồ trùng thân GLB của cùng nhân vật, đứng yên, đi bộ, ngồi; xuất lại như nhau.
#[test]
#[ignore = "cần Antonia + do_mac thật"]
fn do_tren_than_vrm() {
    let mut a = antonia("v_goc", false);
    let tep = [DangXuat::Glb, DangXuat::Vrm].map(|d| a.xuat_dang(d).expect("xuất"));
    let mut xau = Vec::new();
    for id in BO {
        let [mut g, mut v] = [(&tep[0], "v_tu_glb"), (&tep[1], "v_tu_vrm")].map(|(t, ra)| mo(t, ra));
        for u in [&mut g, &mut v] {
            chay(u, &[mac(id, true)]);
        }
        for (clip, giay) in [("", 0.0), ("di_bo", 0.3), ("di_bo", 0.8), ("ngoi", 1.0), ("ngoi", 2.5)] {
            for u in [&mut g, &mut v] {
                chay(u, &[Lenh::ChonClip { cu: None, moi: (!clip.is_empty()).then(|| clip.into()) }, Lenh::DatGiay(giay)]);
            }
            let ((tg, dg), (tv, dv)) = (dang_hien(&g), dang_hien(&v));
            let (t, d) = (lech(&tg, &tv), lech(&dg, &dv));
            println!("KQ {id} {}@{giay}: thân VRM lệch GLB {t:.4} mm, đồ {d:.4} mm", if clip.is_empty() { "đứng" } else { clip });
            // Đứng: trùng. Cử động: VRM chỉ ghi 4 xương mỗi đỉnh (GLB ghi 8) nên thân lệch chút ít (đo 1,61 mm); đồ phải
            // theo thân, không lệch hơn thân.
            let dat = if clip.is_empty() { t < 0.1 && d < 0.1 } else { t < 2.0 && d <= t + 0.1 };
            if !dat {
                xau.push(format!("{id} {clip}@{giay}: thân {t} mm, đồ {d} mm"));
            }
        }
        for u in [&mut g, &mut v] {
            chay(u, &[Lenh::ChonClip { cu: None, moi: None }]);
        }
        for d in [DangXuat::Glb, DangXuat::Vrm] {
            xau.extend(so(&format!("{id} xuất lại {d:?} từ VRM / từ GLB"), &v.xuat_dang(d).expect("xuất"), &g.xuat_dang(d).expect("xuất"), 0.1));
        }
    }
    assert!(xau.is_empty(), "{xau:#?}");
}

/// Lỗi 2: tệp mặc sẵn bộ A → app biết đang mặc A; để yên, đổi sang B, cởi ra đều xuất được đúng như Antonia trong app.
#[test]
#[ignore = "cần Antonia + do_mac thật"]
fn doi_bo_mac_san() {
    let mut xau = Vec::new();
    for keo in [false, true] {
        let mut a = antonia(if keo { "d_goc_keo" } else { "d_goc" }, keo);
        for d in [DangXuat::Glb, DangXuat::Vrm] {
            let tran = a.xuat_dang(d).expect("xuất");
            let tep = BO.map(|id| {
                chay(&mut a, &[mac(id, true)]);
                let t = a.xuat_dang(d).expect("xuất");
                chay(&mut a, &[mac(id, false)]);
                t
            });
            for i in 0..2 {
                let ten = |v: &str| format!("{}{d:?} {} → {v}", if keo { "kéo dáng " } else { "" }, BO[i]);
                let mut m = mo(&tep[i], "d_mo");
                dong_bo_du_an(&mut m.xem, &m.du_an);
                let dang: Vec<&str> = m.xem.chon_do.mon.iter().filter(|x| x.dang_mac).map(|x| &*x.id).collect();
                if dang != [BO[i]] {
                    xau.push(format!("{}: bảng hiện đang mặc {dang:?}", ten("mở")));
                }
                xau.extend(so(&ten("để yên"), &m.xuat_dang(d).expect("xuất"), &tep[i], 0.1));
                chay(&mut m, &[mac(BO[i], false), mac(BO[1 - i], true)]);
                xau.extend(so(&ten(BO[1 - i]), &m.xuat_dang(d).expect("xuất"), &tep[1 - i], 0.1));
                chay(&mut m, &[mac(BO[1 - i], false)]);
                let lot = &m.kho[&TangId::Vai].luoi;
                println!("KQ {}: {} lưới vải còn lại, đồ lót {} tam giác", ten("cởi"), lot.len(), lot.first().map_or(0, |l| l.tam.len()));
                xau.extend(so(&ten("cởi"), &m.xuat_dang(d).expect("xuất"), &tran, 1.0));
            }
        }
    }
    assert!(xau.is_empty(), "{xau:#?}");
}

/// Lỗi 3: mở tệp chưa mặc áo ngoài rồi xuất lại ngay → không to ra, một vật liệu đồ lót, một lưới đồ lót lúc hiện.
#[test]
#[ignore = "cần Antonia thật"]
fn xuat_lai_khong_to_ra() {
    let mut a = antonia("x_goc", false);
    let mut xau = Vec::new();
    for d in [DangXuat::Glb, DangXuat::Vrm] {
        let tep = a.xuat_dang(d).expect("xuất");
        let mut m = mo(&tep, "x_mo");
        xau.extend(so(&format!("{d:?} xuất lại"), &m.xuat_dang(d).expect("xuất"), &tep, 0.1));
        if m.kho[&TangId::Vai].luoi.len() != 1 {
            xau.push(format!("{d:?}: {} lưới vải đang hiện", m.kho[&TangId::Vai].luoi.len()));
        }
    }
    assert!(xau.is_empty(), "{xau:#?}");
}
