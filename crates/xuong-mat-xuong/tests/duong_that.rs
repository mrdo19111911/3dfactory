//! MAT-4.2 trên dữ liệu thật (Antonia): 16 đường (7 × L/R + 2 viền môi) qua mốc NGUỒN (golden NGUON-7.1
//! `vang/nguon/mat_moc.npz`, khớp `mat_khop.npz`), lưới nghỉ + 4 dáng thử `vang/mat/vang_mat.npz`, tam giác
//! `vang/loi/antonia_fk.npz`, mảnh da `vang/nguon/mat_vat_lieu.npz`. Thiếu golden → bỏ qua (hỏng nếu
//! `XUONG_VANG_BAT_BUOC=1`). Xem bảng: `cargo test -p xuong-mat-xuong --test duong_that -- --nocapture`.

#[allow(dead_code)]
mod chung;
mod kc_da;

use kc_da::LuoiBam;
use xuong_kieu::kieu::{DVec3, Vec3};
use xuong_mat_xuong::bang_duong::{dung_duong_mat, moc_tu_khop};
use xuong_mat_xuong::be_mat::BeMat;
use xuong_mat_xuong::duong::{do_dai, do_dai_be_mat, vi_tri_be_mat};
use xuong_mat_xuong::khe;
use xuong_mat_xuong::rai::vong_khe;
use xuong_mat_xuong::duong_sach::{goc_quay, so_diem_trung, GOC_DAO_HUONG, LECH_CAT, VONG_TOI_DA};
use xuong_mat_xuong::kieu::DuongBeMat;
use xuong_vang::kieu::Vang;

const TREN_DA: f64 = 1e-4;
const QUA_MOC: f64 = 1e-3;

fn nap(mien: &str, ca: &str) -> Option<Vang> {
    xuong_vang::nap::nap(mien, ca).expect("đọc golden")
}

/// Mọi dáng của vang_mat (hệ Python → glTF).
fn cac_dang(vm: &Vang) -> (Vec<String>, Vec<Vec<Vec3>>) {
    let ten = vm.chuoi("vao.dang.ten").unwrap();
    let nen = vm.f64("vao.nen").unwrap();
    let n = nen.len() / 3 / ten.len();
    let dang = (0..ten.len())
        .map(|k| nen[k * n * 3..(k + 1) * n * 3].chunks_exact(3).map(|c| Vec3::new(c[0] as f32, c[2] as f32, -c[1] as f32)).collect())
        .collect();
    (ten, dang)
}

/// Cách da lớn nhất (m) của điểm và trung điểm dây cung (kể cả đoạn khép) trên lưới `dinh`.
fn cach_da(d: &DuongBeMat, dinh: &[Vec3], bam: &LuoiBam) -> f64 {
    let p: Vec<DVec3> = vi_tri_be_mat(d, dinh).unwrap().iter().map(|v| v.as_dvec3()).collect();
    let mut q = p.clone();
    q.extend(p.windows(2).map(|w| (w[0] + w[1]) * 0.5));
    if d.kin {
        q.push((p[0] + p[p.len() - 1]) * 0.5);
    }
    q.iter().map(|&x| bam.kc(x)).fold(0.0, f64::max)
}

/// Đo sạch hình học, độc lập với `don_duong`: (số cặp liền nhau trùng, góc quay lớn nhất (độ) ở điểm không
/// ghim và không nằm trong vòng qua khe, số vòng CẮT ĐƯỢC còn sót, số cặp vòng qua khe hở). Vòng = cặp i + 2 ≤ j
/// cùng đoạn mốc cách < VONG_TOI_DA mà cung giữa > 3 × dây (đi ra rồi quay lại). Cắt được = trung điểm dây i–j
/// cách da (đo bằng `kc_da`) ≤ LECH_CAT; không cắt được = đường thật vòng qua đáy một khe HỞ (nối tắt thì rời da).
fn sach(d: &DuongBeMat, p: &[Vec3], bam: &LuoiBam) -> (usize, f32, usize, usize) {
    let la_ghim = |i: usize| d.moc.iter().any(|m| m.1 == i);
    let mut cum = vec![0.0f32];
    for w in p.windows(2) {
        cum.push(cum[cum.len() - 1] + w[0].distance(w[1]));
    }
    let (mut cat_duoc, mut qua_khe, mut trong_khe) = (0, 0, vec![false; p.len()]);
    for i in 0..p.len() {
        for j in i + 2..p.len() {
            let kc = p[i].distance(p[j]);
            if kc < VONG_TOI_DA && cum[j] - cum[i] > 3.0 * kc + 5e-5 && !(i + 1..j).any(la_ghim) {
                if bam.kc(((p[i] + p[j]) * 0.5).as_dvec3()) <= LECH_CAT as f64 {
                    cat_duoc += 1;
                } else {
                    qua_khe += 1;
                    trong_khe[i + 1..j].iter_mut().for_each(|x| *x = true);
                }
            }
        }
    }
    let g = goc_quay(p, d.kin);
    let goc = (0..p.len()).filter(|&i| !la_ghim(i) && !trong_khe[i]).map(|i| g[i]).fold(0.0, f32::max);
    (so_diem_trung(p, d.kin), goc, cat_duoc, qua_khe)
}

/// Rãnh mũi–má: mượt ngắn hơn thô vì đâu? In dây cung hai mốc, độ lệch lớn nhất của thô/mượt khỏi dây cung,
/// Hausdorff mượt → thô, và độ "zíc zắc" của thô (dài thô / dài polyline thô lấy mẫu mỗi 5 điểm).
fn do_ranh(dm: &DuongBeMat, p: &[Vec3], nen: &[Vec3]) {
    let t: Vec<Vec3> = dm.tho.dinh.iter().map(|&v| nen[v as usize]).collect();
    let (a, b) = (t[0], t[t.len() - 1]);
    let lech = |q: Vec3| {
        let u = (b - a).normalize();
        (q - a - u * (q - a).dot(u)).length()
    };
    let gan = |q: Vec3, ds: &[Vec3]| ds.iter().map(|x| x.distance(q)).fold(f32::INFINITY, f32::min);
    let tho_thua: f32 = t.iter().step_by(5).chain(std::iter::once(&b)).collect::<Vec<_>>().windows(2).map(|w| w[0].distance(*w[1])).sum();
    println!(
        "  ranh {}: dây {:.2} mm; lệch khỏi dây max thô {:.2} / mượt {:.2} mm; Hausdorff mượt→thô {:.2}, thô→mượt {:.2} mm; thô thưa {:.2} mm",
        dm.ten, a.distance(b) * 1e3, t.iter().map(|&q| lech(q)).fold(0.0, f32::max) * 1e3, p.iter().map(|&q| lech(q)).fold(0.0, f32::max) * 1e3,
        p.iter().map(|&q| gan(q, &t)).fold(0.0, f32::max) * 1e3, t.iter().map(|&q| gan(q, p)).fold(0.0, f32::max) * 1e3, tho_thua * 1e3
    );
}

#[test]
fn duong_that() {
    let (Some(d), Some(vm), Some(vmoc), Some(vfk), Some(vvl)) =
        (chung::nap(), nap("mat", "vang_mat"), nap("nguon", "mat_moc"), nap("loi", "antonia_fk"), nap("nguon", "mat_vat_lieu"))
    else {
        return;
    };
    let (ten_dang, dang) = cac_dang(&vm);
    let nen = &dang[0];
    assert!(nen.iter().zip(&d.nen).all(|(a, b)| a.distance(*b) < 1e-6), "lưới nghỉ hai golden khác nhau");
    let fk = vfk.f64("vao.dinh").unwrap();
    assert!(fk.chunks_exact(3).zip(nen).all(|(c, p)| (Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32) - *p).length() < 1e-5));
    // Da = mảnh loại 0; chỉ tam giác có cả 3 đỉnh da.
    let (manh, loai) = (vvl.i64("ra.manh_dinh").unwrap(), vvl.i64("ra.manh.loai").unwrap());
    let la_da: Vec<bool> = manh.iter().map(|&m| loai[m as usize] == 0).collect();
    let tam: Vec<[u32; 3]> = vfk.i64("vao.tam").unwrap().chunks_exact(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect();
    let tam_da: Vec<[u32; 3]> = tam.into_iter().filter(|t| t.iter().all(|&i| la_da[i as usize])).collect();
    // Mốc: 48 + 8 ước lượng + 2 mốc môi từ khớp rigify.
    let mut moc: Vec<(String, u32)> = Vec::new();
    for (kt, kc) in [("ra.ten", "ra.chi_so"), ("ra.uoc.ten", "ra.uoc.chi_so")] {
        moc.extend(vmoc.chuoi(kt).unwrap().into_iter().zip(vmoc.i64(kc).unwrap()).map(|(t, i)| (t, i as u32)));
    }
    let moi = moc_tu_khop(nen, &d.khop, Some(&la_da)).expect("mốc môi");
    for ((t, v), (_, k)) in moi.iter().zip(xuong_mat_xuong::bang_duong::MOC_TU_KHOP) {
        let kc = d.khop.tim(k).unwrap().vi_tri(nen).distance(nen[*v as usize]) * 1e3;
        println!("mốc {t} = đỉnh {v}, cách khớp {k} {kc:.2} mm");
        assert!(kc < 3.0, "khớp → đỉnh da quá xa");
    }
    moc.extend(moi);

    let t0 = std::time::Instant::now();
    let be = BeMat::moi(nen, &tam_da).unwrap();
    let duong = dung_duong_mat(&be, &moc).expect("dựng 16 đường");
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    assert_eq!(duong.len(), 16);
    let bam: Vec<LuoiBam> = dang.iter().map(|g| LuoiBam::moi(g, &tam_da, 0.004)).collect();

    println!("{:<16} {:>5} {:>8} {:>8} {:>9} {:>9} {:>9} {:>9}", "đường", "điểm", "thô mm", "mượt mm", "bước max", "cách da", "qua mốc", "dáng max");
    let (mut da_max, mut moc_max, mut dang_max, mut tong_khe) = (0.0f64, 0.0f64, 0.0f64, 0usize);
    for dm in &duong {
        let p = vi_tri_be_mat(dm, nen).unwrap();
        let buoc = p.windows(2).map(|w| w[0].distance(w[1])).fold(0.0f32, f32::max);
        let cd = cach_da(dm, nen, &bam[0]);
        let qm = dm.moc.iter().map(|(t, _)| {
            let m = nen[moc.iter().find(|x| &x.0 == t).unwrap().1 as usize];
            p.iter().map(|q| q.distance(m) as f64).fold(f64::INFINITY, f64::min)
        }).fold(0.0, f64::max);
        // Sạch hình học: không hai điểm liền nhau trùng, không đảo hướng ~180° (ngoài vòng qua khe hở), không còn
        // vòng nào cắt được mà vẫn bám da.
        let (trung, goc, cat_duoc, qua_khe) = sach(dm, &p, &bam[0]);
        println!("  {:<14} trùng {trung}, góc quay max {goc:.1}°, vòng cắt được {cat_duoc}, cặp vòng qua khe hở {qua_khe}", "");
        assert_eq!(trung, 0, "{}: điểm trùng", dm.ten);
        assert!(goc < GOC_DAO_HUONG, "{}: đảo hướng {goc}°", dm.ten);
        assert_eq!(cat_duoc, 0, "{}: còn nhánh quay lại cắt được", dm.ten);
        tong_khe += qua_khe;
        if dm.ten.starts_with("ranh_mui_ma") {
            do_ranh(dm, &p, nen);
        }
        let dd = (1..dang.len()).map(|k| cach_da(dm, &dang[k], &bam[k])).fold(0.0, f64::max);
        println!(
            "{:<16} {:>5} {:>8.2} {:>8.2} {:>9.3} {:>9.5} {:>9.5} {:>9.5}",
            dm.ten, p.len(), do_dai(&dm.tho, nen) * 1e3, do_dai_be_mat(dm, nen).unwrap() * 1e3, buoc * 1e3, cd * 1e3, qm * 1e3, dd * 1e3
        );
        // Mượt thường ngắn hơn thô; chỗ vá khe (khe môi) đi xuống đáy khe nên có thể dài hơn chút.
        assert!(do_dai_be_mat(dm, nen).unwrap() <= do_dai(&dm.tho, nen) * 1.1, "{}: mượt dài hơn thô quá 10 %", dm.ten);
        assert!(buoc <= 1.05e-3, "{}: bước {buoc}", dm.ten);
        (da_max, moc_max, dang_max) = (da_max.max(cd), moc_max.max(qm), dang_max.max(dd));
    }
    println!("dựng 16 đường: {ms:.0} ms; cách da max {:.5} mm (≤ 0,1); qua mốc max {:.5} mm (≤ 1)", da_max * 1e3, moc_max * 1e3);
    println!("4 dáng {:?}: cách da max {:.5} mm", &ten_dang[1..], dang_max * 1e3);
    assert!(da_max < TREN_DA && moc_max < QUA_MOC && dang_max < TREN_DA);
    println!("cặp điểm thuộc vòng qua khe hở (đường thật trên da, không cắt): {tong_khe}");
    assert_eq!(tong_khe, 0, "còn đường vòng xuống đáy khe (không chứa mốc)");
    // Không điểm nào nằm trên tam giác có đỉnh trong lòng khe; vòng còn lại (vong_khe) chỉ là góc nhọn quanh mốc.
    let kh = khe::dinh_trong_khe(nen, &tam_da);
    println!("đỉnh da trong lòng khe: {}", kh.iter().filter(|&&b| b).count());
    for dm in &duong {
        let cham = dm.diem.iter().filter(|k| k.chi_so.iter().any(|&v| kh[v as usize])).count();
        let p = vi_tri_be_mat(dm, nen).unwrap();
        let vong: Vec<_> = vong_khe(&p, dm.kin).into_iter().map(|(i, j)| (i, j, dm.moc.iter().find(|m| m.1 > i && m.1 < j).map(|m| m.0.clone()))).collect();
        if !vong.is_empty() {
            println!("  {}: vòng (i, j, mốc bên trong) {vong:?}", dm.ten);
        }
        assert_eq!(cham, 0, "{}: điểm trong lòng khe", dm.ten);
        assert!(vong.iter().all(|v| v.2.is_some()), "{}: vòng không quanh mốc", dm.ten);
    }

    // Đối xứng: đường L soi gương qua x = 0 so với đường R cùng tên (độ dài và Hausdorff một chiều).
    for k in (0..14).step_by(2) {
        let (l, r) = (vi_tri_be_mat(&duong[k], nen).unwrap(), vi_tri_be_mat(&duong[k + 1], nen).unwrap());
        let h = l.iter().map(|p| {
            let g = Vec3::new(-p.x, p.y, p.z);
            r.iter().map(|q| q.distance(g)).fold(f32::INFINITY, f32::min)
        }).fold(0.0f32, f32::max);
        let dl = (do_dai_be_mat(&duong[k], nen).unwrap() - do_dai_be_mat(&duong[k + 1], nen).unwrap()).abs();
        println!("đối xứng {:<14} lệch dài {:.3} mm, Hausdorff gương {:.3} mm", duong[k].ten, dl * 1e3, h * 1e3);
    }
}
