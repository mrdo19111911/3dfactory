//! Mắt và lông mi trên Antonia thật: mống nằm đúng trục mắt ở 5 dáng mặt, gốc mi bám bờ mí khi mở/nhắm, mi không
//! xuyên nhãn cầu, GLB xuất đúng màu + giữ chỉ số đỉnh; bảng ô vật liệu khớp `vang/mat/vat_lieu_mat.npz`.
mod mat_mi_chung;
use mat_mi_chung::*;
use xuong_app::ghep::mat_mi::{BoPhan, PhanMat};
use xuong_app::kieu::{Lenh, NgoaiHinh};
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::{Anh, NhanVat, Vec2, Vec3};

const DIEM: usize = 6;

/// Một mắt sau khi dựng: cầu khớp (tâm, R), điểm con ngươi VẼ (uv = 0,5) và trục thật = pháp đĩa mống khuất.
struct Mat {
    tam: Vec3,
    r: f32,
    nguoi: Vec3,
    tam_mong: Vec3,
    truc: Vec3,
}

/// Trục lấy từ các tam giác mống/con ngươi KHÔNG vẽ (`nv.tam` trừ mọi `p.tam`) = hình học độc lập với uv.
fn mat(p: &PhanMat, nv: &NhanVat, dinh: &[Vec3], dau: f32) -> Mat {
    let ben = |t: &&[u32; 3]| nv.dinh[t[0] as usize].x * dau > 0.0;
    let ve: Vec<&[u32; 3]> = p.tam[BoPhan::Mat as usize].iter().filter(ben).collect();
    let mut cau: Vec<u32> = ve.iter().flat_map(|t| **t).collect();
    cau.sort_unstable();
    cau.dedup();
    // Lòng trắng (uv xa tâm, bỏ giác mạc lồi) để khớp cầu.
    let trang: Vec<Vec3> = cau.iter().filter(|&&i| p.uv[i as usize].distance(Vec2::splat(0.5)) > 0.26).map(|&i| dinh[i as usize]).collect();
    let (tam, r) = khop_cau(&trang);
    let co: std::collections::HashSet<[u32; 3]> = p.tam.iter().flatten().copied().collect();
    let khuat: Vec<[Vec3; 3]> = nv.tam.iter().filter(|t| !co.contains(*t)).filter(ben).map(|t| t.map(|i| dinh[i as usize])).collect();
    assert!(!khuat.is_empty(), "không thấy đĩa mống");
    let s = khuat.iter().map(|[a, b, c]| (*b - *a).cross(*c - *a)).sum::<Vec3>().normalize();
    let tam_mong = khuat.iter().flatten().sum::<Vec3>() / (khuat.len() * 3) as f32;
    let truc = s * (tam_mong - tam).dot(s).signum();
    let nguoi = ve.iter().find_map(|t| {
        let [a, b, c] = t.map(|i| p.uv[i as usize]);
        let (u, v, q) = (b - a, c - a, Vec2::splat(0.5) - a);
        let d = u.perp_dot(v);
        let (s, w) = (q.perp_dot(v) / d, u.perp_dot(q) / d);
        (s >= -1e-4 && w >= -1e-4 && s + w <= 1.0001).then(|| {
            let [a, b, c] = t.map(|i| dinh[i as usize]);
            a + (b - a) * s + (c - a) * w
        })
    });
    Mat { tam, r, nguoi: nguoi.expect("không có điểm uv 0,5"), tam_mong, truc }
}

#[test]
#[ignore = "cần Antonia thật"]
fn mong_nam_tren_truc_mat_o_5_dang() {
    let (mut n, p) = nguon();
    for (ten, ds) in DANG {
        let nv = dung(&mut n, ds);
        let hai = [1.0, -1.0].map(|d| mat(&p, &nv, &nv.dinh, d));
        for m in &hai {
            let v = m.nguoi - m.tam_mong;
            let lech = (v - m.truc * v.dot(m.truc)).length();
            let goc = (m.nguoi - m.tam).normalize().dot(m.truc).clamp(-1.0, 1.0).acos().to_degrees();
            println!("{ten}: con ngươi vẽ lệch trục {:.3} mm, hướng từ tâm cầu lệch {goc:.2}°, R {:.2} mm", lech * 1e3, m.r * 1e3);
            assert!(lech <= 3e-4 && goc <= 3.0 && m.nguoi.z > m.tam.z, "{ten}");
        }
        let guong = Vec3::new(-hai[1].truc.x, hai[1].truc.y, hai[1].truc.z);
        let hop = hai[0].truc.dot(guong).clamp(-1.0, 1.0).acos().to_degrees();
        println!("{ten}: hai trục {:?} / {:?}, lệch gương {hop:.2}°", hai[0].truc, hai[1].truc);
        assert!(hop <= 1.0, "{ten}: hai mắt lệch hướng {hop}°");
    }
}

/// Khoảng cách điểm–đoạn.
fn toi_doan(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-12)).clamp(0.0, 1.0);
    p.distance(a + (b - a) * t)
}

/// Từ tâm mắt `c` đi về phía `q`: khoảng cách tới mặt mắt THẬT (mọi tam giác mắt đang vẽ).
fn mat_cau(c: Vec3, q: Vec3, cau: &[[Vec3; 3]]) -> f32 {
    let h = (q - c).normalize();
    let cat = |[a, b, e]: &[Vec3; 3]| {
        let (u, v, w) = (*b - *a, *e - *a, c - *a);
        let k = h.cross(v);
        let det = u.dot(k);
        let (s, l) = (w.dot(k) / det, h.dot(w.cross(u)) / det);
        let t = v.dot(w.cross(u)) / det;
        (s >= 0.0 && l >= 0.0 && s + l <= 1.0 && t > 0.0).then_some(t)
    };
    cau.iter().filter_map(cat).fold(0.0, f32::max)
}

/// Bờ mí = cạnh lưới da gần gốc mi nhất lúc MỞ (chọn từ vị trí, không dùng dữ liệu bám).
#[test]
#[ignore = "cần Antonia thật"]
fn goc_mi_bam_bo_mi_khi_mo_va_nham() {
    let (mut n, p) = nguon();
    for (ten, ds) in DANG {
        let nv = dung(&mut n, ds);
        let da = &p.tam[BoPhan::Da as usize];
        let nghi = gat(&nv, &[]);
        let goc: Vec<Vec3> = p.long_mi.vi_tri(&nghi.0, &nghi.1).into_iter().step_by(DIEM).collect();
        let gan: Vec<[u32; 3]> = da.iter().filter(|t| goc.iter().step_by(40).any(|g| g.distance(nv.dinh[t[0] as usize]) < 0.02)).copied().collect();
        let canh: Vec<(u32, u32)> = goc
            .iter()
            .map(|g| {
                let c = gan.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]);
                let kc = |e: &(u32, u32)| toi_doan(*g, nv.dinh[e.0 as usize], nv.dinh[e.1 as usize]);
                c.min_by(|a, b| kc(a).total_cmp(&kc(b))).unwrap()
            })
            .collect();
        for (tt, nut) in [("mở", 0.0), ("nửa", 0.5), ("nhắm", 1.0)] {
            let (d, f) = gat(&nv, &[("eyeBlinkLeft", nut), ("eyeBlinkRight", nut)]);
            let v = p.long_mi.vi_tri(&d, &f);
            let xa = v.iter().step_by(DIEM).zip(&canh).map(|(g, e)| toi_doan(*g, d[e.0 as usize], d[e.1 as usize])).fold(0.0, f32::max);
            let hai = [1.0, -1.0].map(|s| mat(&p, &nv, &d, s));
            let cau: Vec<[Vec3; 3]> = p.tam[BoPhan::Mat as usize].iter().map(|t| t.map(|i| d[i as usize])).collect();
            // Độ ăn vào cầu mắt (mm) của từng điểm gốc → ngọn, lớn nhất mọi sợi; và của chính bờ mí.
            let an = |q: &Vec3| (mat_cau(hai[usize::from(q.x < 0.0)].tam, *q, &cau) - q.distance(hai[usize::from(q.x < 0.0)].tam)) * 1e3;
            let sau: Vec<f32> = (0..DIEM).map(|j| v.iter().skip(j).step_by(DIEM).map(an).fold(f32::MIN, f32::max)).collect();
            let mi_sau = canh.iter().flat_map(|e| [d[e.0 as usize], d[e.1 as usize]]).map(|q| an(&q)).fold(f32::MIN, f32::max);
            println!("{ten}, {tt}: gốc mi xa bờ mí nhất {:.3} mm; ăn vào cầu mắt gốc→ngọn {sau:.2?} mm, chính bờ mí {mi_sau:.2} mm ({} sợi)", xa * 1e3, canh.len());
            assert!(xa <= 5e-4, "{ten}, {tt}: gốc mi rời bờ mí {xa}");
            // Giữa chừng chớp, chính bờ mí của hình chớp có sẵn lún vào cầu (đi thẳng thay vì đi cung) nên gốc lún theo.
            let tu = usize::from(mi_sau > 0.0);
            assert!(sau[tu..].iter().all(|x| *x <= 0.0), "{ten}, {tt}: mi xuyên cầu mắt {sau:?}");
        }
    }
}

/// Lông mày nằm trên da và nằm trên mắt, cả khi nhướn và cau.
#[test]
#[ignore = "cần Antonia thật"]
fn long_may_om_da_khi_nhuon_va_cau() {
    let (mut n, p) = nguon();
    let nv = dung(&mut n, &[]);
    let mut cao = Vec::new();
    for nut in [&[][..], &[("browInnerUp", 1.0), ("browOuterUpLeft", 1.0), ("browOuterUpRight", 1.0)], &[("browDownLeft", 1.0), ("browDownRight", 1.0)]] {
        let (d, f) = gat(&nv, nut);
        let v = p.long_may.vi_tri(&d, &f);
        let lech = v.iter().zip(&p.long_may.diem).map(|(q, b)| q.distance((0..3).map(|k| d[b.tam[k] as usize] * b.w[k]).sum())).fold(0.0, f32::max);
        cao.push(v.iter().map(|q| q.y).sum::<f32>() / v.len() as f32);
        assert!(lech <= 1e-3, "sợi mày rời da {lech}");
        // Mọi sợi nằm cao hơn gốc mi cao nhất (bờ mí trên).
        let (thap, mi) = (v.iter().map(|q| q.y).fold(f32::MAX, f32::min), p.long_mi.vi_tri(&d, &f).iter().step_by(DIEM).map(|q| q.y).fold(f32::MIN, f32::max));
        println!("điểm mày thấp nhất trên bờ mí trên {:.1} mm", (thap - mi) * 1e3);
        assert!(thap > mi, "sợi mày chạm mí");
    }
    println!("độ cao trung bình lông mày: nghỉ/nhướn/cau {cao:?}");
    assert!(cao[1] > cao[0] + 1e-3 && cao[2] < cao[0] - 5e-4, "{cao:?}");
}

#[test]
#[ignore = "cần vang/mat"]
fn o_vat_lieu_khop_dap_an() {
    let goc = xuong_app::ghep::goc_du_an();
    let o = xuong_npz::npz::Npz::mo(&goc.join("xuong/vang/mat/vat_lieu_mat.npz")).unwrap().doc("ra.vat_lieu_mat").unwrap().i64().unwrap();
    let co: Vec<i64> = include_bytes!("../du_lieu/o_vat_lieu_antonia.u8").iter().map(|b| i64::from(*b)).collect();
    assert_eq!(o, co);
}

/// Xuất GLB qua đúng đường của app: thân giữ đỉnh 0..N, có vật liệu mắt đúng màu đã chọn, lông mi có nút gạt chớp.
#[test]
#[ignore = "cần Antonia thật"]
fn glb_xuat_dung_mau_va_giu_chi_so_dinh() {
    let (n, p) = nguon();
    let mut u = UngDungXuong::moi_ghep(n, None);
    let chon = NgoaiHinh { mau_mat: [0.08, 0.22, 0.55], mau_moi: Some([0.5, 0.1, 0.1]), ..NgoaiHinh::default() };
    u.xu_ly(&[Lenh::DatNgoaiHinh(chon)]);
    assert!(u.cho_tinh_xong(std::time::Duration::from_secs(300)), "{:?}", u.nhat_ky.xem());
    let goc = u.nhan_vat_hien_tai().unwrap().dinh.clone();
    let thu = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("mat_mi");
    std::fs::create_dir_all(&thu).unwrap();
    for duoi in ["glb", "vrm"] {
        let t = thu.join(format!("mat.{duoi}"));
        u.xuat_tep(&t).unwrap_or_else(|e| panic!("{e:?}"));
        let d = xuong_glb::kieu::doc_tep(&t).unwrap();
        let nv = &d.nhan_vat;
        println!("{duoi}: thân {} đỉnh → tệp {} đỉnh, vật liệu {:?}", goc.len(), nv.dinh.len(), d.vat_lieu.iter().map(|v| &v.ten).collect::<Vec<_>>());
        let lech = goc.iter().zip(&nv.dinh).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
        assert!(nv.dinh.len() > goc.len() && lech < 1e-5, "{duoi}: đỉnh thân đổi chỗ, lệch {lech}");
        for ten in ["da", "mat", "rang", "loi", "luoi", "mong", "long_mi", "long_may"] {
            assert!(d.vat_lieu.iter().any(|v| v.ten == ten), "{duoi}: thiếu vật liệu {ten}");
        }
        let k = d.vat_lieu.iter().position(|v| v.ten == "mat").unwrap();
        let mong = mau_tai(&d.anh[d.vat_lieu[k].anh_mau.unwrap() as usize], 0.5 + 0.13, 0.5);
        println!("{duoi}: màu mống trong ảnh {mong:?}");
        assert!(mong[2] > mong[1] && mong[1] > mong[0], "{duoi}: mống phải xanh dương: {mong:?}");
        // Nhóm mắt dùng đúng các đỉnh của mắt trên thân.
        let nhom = nv.nhom.iter().find(|g| g.vat_lieu == k as u32).expect("nhóm mắt");
        // Mọi nhóm dùng chung một bộ đỉnh trong tệp; bộ đọc chép bộ đó cho từng nhóm → lấy phần dư.
        let so = nv.dinh.len() / nv.nhom.len();
        let mut a: Vec<[u32; 3]> = nv.tam[nhom.tam.start as usize..nhom.tam.end as usize].iter().map(|t| t.map(|i| i % so as u32)).collect();
        let mut b = p.tam[BoPhan::Mat as usize].clone();
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, b, "{duoi}: tam giác mắt");
        let chop = nv.hinh.iter().find(|h| h.ten == "eyeBlinkLeft").expect("nút gạt chớp");
        let mi = chop.chi_so.iter().zip(&chop.delta).filter(|(i, _)| **i as usize % so >= goc.len()).map(|(_, d)| d.length()).fold(0.0, f32::max);
        assert!(mi > 3e-3, "{duoi}: lông mi không theo mí ({mi})");
        if duoi == "glb" {
            assert!(nv.uv.is_some() && nv.hinh.iter().all(|h| h.chi_so.iter().all(|i| (*i as usize) < nv.dinh.len())));
        }
    }
}

/// Mi và mày trong GLB = đúng lưới app vẽ (dải sợi + lớp nền, cùng thứ tự tam giác), kể cả khi nhắm mắt; uv trỏ vào ảnh
/// dải màu đi từ màu lông (0,25) tới màu da (0,75).
#[test]
#[ignore = "cần Antonia thật"]
fn glb_co_nen_va_uv_cua_mi_may() {
    let (n, p) = nguon();
    let mut u = UngDungXuong::moi_ghep(n, None);
    assert!(u.cho_tinh_xong(std::time::Duration::from_secs(300)), "{:?}", u.nhat_ky.xem());
    let t = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("mat_mi_nen.glb");
    u.xuat_tep(&t).unwrap_or_else(|e| panic!("{e:?}"));
    let (d, goc) = (xuong_glb::kieu::doc_tep(&t).unwrap(), u.nhan_vat_hien_tai().unwrap());
    let (nv, so) = (&d.nhan_vat, (d.nhan_vat.dinh.len() / d.nhan_vat.nhom.len()) as u32);
    let mau_da = mau_tai(&d.anh[d.vat_lieu.iter().find(|v| v.ten == "da").unwrap().anh_mau.unwrap() as usize], 0.1, 0.5);
    for nut in [&[][..], &[("eyeBlinkLeft", 1.0), ("eyeBlinkRight", 1.0)]] {
        let ((dinh, phap), tep) = (gat(&goc, nut), gat(nv, nut).0);
        let app = p.luoi(dinh, phap);
        for (ten, b) in [("long_mi", BoPhan::LongMi), ("long_may", BoPhan::LongMay)] {
            let (k, l) = (d.vat_lieu.iter().position(|v| v.ten == ten).unwrap(), &app[b as usize]);
            let g = nv.nhom.iter().find(|g| g.vat_lieu == k as u32).expect("nhóm");
            let tam = &nv.tam[g.tam.start as usize..g.tam.end as usize];
            let dau = tam.iter().flatten().min().unwrap();
            assert!(tam.iter().map(|t| t.map(|i| i - dau)).eq(l.tam.iter().copied()), "{ten}: tam giác khác app");
            assert!(dau % so >= goc.dinh.len() as u32, "{ten}: lẫn đỉnh thân");
            let cua = |i: usize| *dau as usize + i;
            let lech = l.vi_tri.iter().enumerate().map(|(i, v)| v.distance(tep[cua(i)])).fold(0.0, f32::max);
            let (uv, uv_app) = (nv.uv.as_ref().unwrap(), l.uv.as_ref().unwrap());
            let lech_uv = uv_app.iter().enumerate().map(|(i, v)| (uv[cua(i)].x - 0.25 - 0.5 * v.y).abs()).fold(0.0, f32::max);
            let anh = &d.anh[d.vat_lieu[k].anh_mau.expect("thiếu ảnh dải màu") as usize];
            let (long, da) = (mau_tai(anh, 0.1, 0.5), mau_tai(anh, 0.9, 0.5));
            println!("{ten}: {} đỉnh, {} tam giác, lệch app {:.4} mm, uv {lech_uv:.6}, dải màu {long:?} → {da:?}", l.vi_tri.len(), l.tam.len(), lech * 1e3);
            assert!(lech < 1e-5 && lech_uv < 1e-5, "{ten}: lệch {lech}, uv {lech_uv}");
            assert!(da == mau_da && long[0] < da[0] / 2, "{ten}: dải màu {long:?} → {da:?}, da {mau_da:?}");
        }
    }
}

/// Màu sRGB (0..255) của ảnh tại uv.
fn mau_tai(a: &Anh, u: f32, v: f32) -> [u8; 3] {
    let t = xuong_anh::png::ra_rgba8(a).expect("đọc ảnh");
    let i = ((v * t.cao as f32) as usize * t.rong as usize + (u * t.rong as f32) as usize) * 4;
    [t.dl[i], t.dl[i + 1], t.dl[i + 2]]
}

/// Đo (không chấm): thời gian dựng lưới bộ phận mỗi khung và số đỉnh từng lưới.
#[test]
#[ignore = "cần Antonia thật"]
fn do_toc_do_luoi_bo_phan() {
    let (mut n, p) = nguon();
    let (d, f) = gat(&dung(&mut n, &[]), &[]);
    let ms = |lam: &dyn Fn()| {
        let mut t: Vec<f64> = (0..101).map(|_| { let a = std::time::Instant::now(); lam(); a.elapsed().as_secs_f64() * 1e3 }).collect();
        t.sort_by(f64::total_cmp);
        t[50]
    };
    let l = p.luoi(d.clone(), f.clone());
    println!("số đỉnh theo BO_PHAN: {:?}", l.iter().map(|l| l.vi_tri.len()).collect::<Vec<_>>());
    println!("trung vị 101 lần: cả bộ {:.2} ms, riêng lông mu {:.2} ms, hai lượt chép thân {:.2} ms", ms(&|| drop(std::hint::black_box(p.luoi(d.clone(), f.clone())))), ms(&|| drop(std::hint::black_box(p.long_mu.luoi(&d, &f)))), ms(&|| drop(std::hint::black_box((d.clone(), f.clone())))));
}

/// Há hết cỡ không được kéo cạnh nào của răng, lợi, lưỡi dài thêm quá 15 mm (cột đỏ treo giữa miệng).
#[test]
#[ignore = "cần Antonia thật"]
fn ha_mieng_khong_keo_gian_trong_mieng() {
    let (n, p) = nguon();
    let mut u = UngDungXuong::moi_ghep(n, None);
    assert!(u.cho_tinh_xong(std::time::Duration::from_secs(300)), "{:?}", u.nhat_ky.xem());
    let nv = u.nhan_vat_hien_tai().unwrap();
    let luoi = |nut: &[(&str, f32)]| {
        let (d, f) = gat(&nv, nut);
        p.luoi(d, f)
    };
    let (nghi, mut hong) = (luoi(&[]), Vec::new());
    for muc in [0.25, 0.5, 1.0] {
        let ha = luoi(&[("jawOpen", muc)]);
        for b in [BoPhan::Rang, BoPhan::Loi, BoPhan::Luoi] {
            let (a, c) = (&nghi[b as usize], &ha[b as usize]);
            let canh = a.tam.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]);
            let dai = |l: &[Vec3], (i, j): (u32, u32)| l[i as usize].distance(l[j as usize]);
            let them = canh.map(|e| dai(&c.vi_tri, e) - dai(&a.vi_tri, e)).fold(0.0, f32::max) * 1e3;
            println!("há {muc}: {b:?} dài thêm tối đa {them:.1} mm");
            if them > 15.0 {
                hong.push((muc, b, them));
            }
        }
    }
    assert!(hong.is_empty(), "{hong:?}");
}

/// Đo (không chấm): mỗi hình của nhân vật app dựng (sau khi luồng nền xong) ghi một dòng `tên số_đỉnh tổng|Δ| max|Δ|`
/// vào `MAT_RA/hinh_<MAT_NHAN>.txt`, để so trước/sau khi đổi nhóm trọng số mặt.
#[test]
#[ignore = "cần Antonia thật"]
fn luu_hinh_mat() {
    let Ok(ra) = std::env::var("MAT_RA") else { return };
    let (n, _) = nguon();
    let mut u = UngDungXuong::moi_ghep(n, None);
    assert!(u.cho_tinh_xong(std::time::Duration::from_secs(300)), "{:?}", u.nhat_ky.xem());
    let nv = u.nhan_vat_hien_tai().unwrap();
    let mut s = String::new();
    for h in &nv.hinh {
        let (tong, max) = h.delta.iter().fold((0f64, 0f32), |(t, m), d| (t + d.length() as f64, m.max(d.length())));
        s += &format!("{} {} {:.6} {:.6}\n", h.ten, h.chi_so.len(), tong, max);
    }
    std::fs::write(std::path::Path::new(&ra).join(format!("hinh_{}.txt", std::env::var("MAT_NHAN").unwrap_or_default())), s).unwrap();
}
