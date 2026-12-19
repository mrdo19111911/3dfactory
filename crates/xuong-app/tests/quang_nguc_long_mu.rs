//! Mặt nạ quầng ngực (uv.y) và lông vùng kín trên Antonia thật: đúng chỗ, đối xứng, tất định, sợi không chui vào
//! da; lông mu đang tắt nên không vẽ, không xuất. Khớp kiểm lấy từ khung VRM (nguồn độc lập với khớp nguồn).
mod mat_mi_chung;
use mat_mi_chung::*;
use xuong_app::ghep::mat_mi::{BoPhan, PhanMat, BO_PHAN};
use xuong_app::kieu::{NgoaiHinh, TangId};
use xuong_kieu::kieu::{NhanVat, Vec3};

const DIEM: usize = 6;

fn khop(nv: &NhanVat, ten: &str) -> Vec3 {
    nv.khung.vrm(ten).map(|i| nv.khung.dau(i)).unwrap_or_else(|| panic!("thiếu xương {ten}"))
}

/// Đỉnh chỉ thuộc da (không thuộc bộ phận mặt nào khác).
fn chi_da(p: &PhanMat, n: usize) -> Vec<usize> {
    let mut loai = vec![0u8; n];
    p.tam[BoPhan::Da as usize].iter().flatten().for_each(|&i| loai[i as usize] |= 1);
    p.tam[1..].iter().flatten().flatten().for_each(|&i| loai[i as usize] |= 2);
    (0..n).filter(|&i| loai[i] == 1).collect()
}

#[test]
#[ignore = "cần Antonia thật"]
fn mat_na_quang_nguc_dung_cho_va_doi_xung() {
    let (mut n, p) = nguon();
    let nv = dung(&mut n, &[]);
    let d = &nv.dinh;
    let da = chi_da(&p, d.len());
    let (vai, hong, co) = (khop(&nv, "leftUpperArm"), khop(&nv, "hips"), khop(&nv, "neck"));
    // Tâm kiểm: đỉnh da nhô trước nhất ở nửa trên thân, mỗi bên.
    for dau in [1.0f32, -1.0] {
        let trong = |q: Vec3| q.y > (hong.y + vai.y) * 0.5 && q.y < vai.y && q.x * dau > 0.03 && q.x * dau < vai.x.abs();
        let i = da.iter().copied().filter(|&i| trong(d[i])).max_by(|a, b| d[*a].z.total_cmp(&d[*b].z)).unwrap();
        println!("tâm bên {dau}: {:?}, mặt nạ {:.3}", d[i], p.uv[i].y);
        assert!(p.uv[i].y > 0.5, "mặt nạ tại tâm {dau} = {}", p.uv[i].y);
    }
    let co_mat_na: Vec<usize> = da.iter().copied().filter(|&i| p.uv[i].y > 0.0).collect();
    println!("{} đỉnh có mặt nạ", co_mat_na.len());
    assert!(co_mat_na.len() > 20);
    let tay = [khop(&nv, "leftHand"), khop(&nv, "rightHand")];
    let nguc = khop(&nv, "chest");
    for &i in &da {
        let q = d[i];
        let cho = if q.y > co.y { "mặt/đầu" } else if tay.iter().any(|t| t.distance(q) < 0.12) { "bàn tay" } else if q.z < nguc.z - 0.02 { "lưng" } else { continue };
        assert_eq!(p.uv[i].y, 0.0, "{cho}: đỉnh {i} có mặt nạ");
    }
    // Đối xứng: đỉnh gương (gần (−x, y, z) nhất).
    let (mut lech, mut xa) = (0.0f32, 0.0f32);
    for &i in &co_mat_na {
        let g = d[i] * Vec3::new(-1.0, 1.0, 1.0);
        let j = da.iter().copied().min_by(|a, b| d[*a].distance_squared(g).total_cmp(&d[*b].distance_squared(g))).unwrap();
        xa = xa.max(d[j].distance(g));
        lech = lech.max((p.uv[i].y - p.uv[j].y).abs());
    }
    println!("gương: đỉnh lệch tối đa {:.2e} m, mặt nạ lệch {lech:.2e}", xa);
    assert!(lech < 1e-3, "mặt nạ lệch trái/phải {lech}");
}

#[test]
#[ignore = "cần Antonia thật"]
fn quang_nguc_va_long_mu_tat_dinh() {
    let (_, a) = nguon();
    let (_, b) = nguon();
    let bit = |p: &PhanMat| p.uv.iter().flat_map(|u| [u.x.to_bits(), u.y.to_bits()]).collect::<Vec<_>>();
    assert_eq!(bit(&a), bit(&b), "uv khác nhau giữa hai lần");
    assert_eq!(a.long_mu, b.long_mu, "lông mu khác nhau giữa hai lần");
}

/// Khoảng cách điểm–đoạn.
fn toi_doan(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-12)).clamp(0.0, 1.0);
    p.distance(a + (b - a) * t)
}

#[test]
#[ignore = "cần Antonia thật"]
fn long_mu_nam_dung_vung_va_khong_chui_vao_da() {
    let (mut n, p) = nguon();
    let nv = dung(&mut n, &[]);
    let (d, f) = gat(&nv, &[]);
    let s = &p.long_mu;
    assert!(s.diem.len() % DIEM == 0 && s.diem.len() / DIEM > 1000, "{} điểm", s.diem.len());
    let v = s.vi_tri(&d, &f);
    let (ht, hp) = (khop(&nv, "leftUpperLeg"), khop(&nv, "rightUpperLeg"));
    let (m, w) = ((ht + hp) * 0.5, ht.distance(hp));
    let da = chi_da(&p, d.len());
    let gan: Vec<usize> = da.iter().copied().filter(|&i| d[i].distance(m) < 0.8 * w && d[i].z > m.z).collect();
    let (mut kc, mut ngang, mut duoi_goc, mut duoi_da) = (0.0f32, 0.0f32, f32::MAX, f32::MAX);
    for (soi, bam) in v.chunks_exact(DIEM).zip(s.diem.chunks_exact(DIEM)) {
        let g = soi[0];
        kc = kc.max(toi_doan(g, ht, hp));
        ngang = ngang.max((g.x - m.x).abs());
        assert!(g.z > m.z, "gốc {g:?} sau khớp háng");
        let b = bam[0];
        let n_goc = (0..3).map(|k| f[b.tam[k] as usize] * b.w[k]).sum::<Vec3>().normalize();
        soi[1..].iter().for_each(|q| duoi_goc = duoi_goc.min((*q - g).dot(n_goc)));
        let ngon = soi[DIEM - 1];
        let j = gan.iter().copied().min_by(|a, b| d[*a].distance_squared(ngon).total_cmp(&d[*b].distance_squared(ngon))).unwrap();
        duoi_da = duoi_da.min((ngon - d[j]).dot(f[j]));
    }
    println!("W {:.3} m; gốc xa đoạn hai khớp háng nhất {:.3} m, |x| lớn nhất {:.3} m", w, kc, ngang);
    println!("thấp nhất theo pháp tuyến gốc {:.2} mm, ngọn dưới da gần nhất {:.2} mm", duoi_goc * 1e3, duoi_da * 1e3);
    // Da trước mu nằm trước khớp háng ~0,6 W (Antonia) nên ngưỡng tính cả bề sâu đó.
    assert!(kc < 0.9 * w, "gốc sợi ra khỏi vùng mu ({kc} m)");
    assert!(ngang < 0.4 * w, "vùng quá rộng ({ngang} m)");
    assert!(duoi_goc > 0.0, "sợi chui vào da tại gốc ({duoi_goc})");
    assert!(duoi_da > -1e-3, "ngọn sợi chui vào thân ({duoi_da})");
    let l = s.luoi(&d, &f);
    assert!(!l.tam.is_empty() && l.vi_tri.iter().all(|q| q.is_finite()));
}

/// Lông mu đang tắt: 9 lưới, lưới thứ 9 ẩn trong cảnh, không có vật liệu xuất.
#[test]
#[ignore = "cần Antonia thật"]
fn long_mu_tat_khong_ve_khong_xuat() {
    let (mut n, p) = nguon();
    let nv = dung(&mut n, &[]);
    let (d, f) = gat(&nv, &[]);
    let nh = NgoaiHinh::default();
    assert_eq!(BO_PHAN.len(), 9);
    assert_eq!(BO_PHAN[8], BoPhan::LongMu);
    assert_eq!(p.luoi(d.clone(), f.clone()).len(), BO_PHAN.len());
    // Tắt: vẫn đủ 9 lưới (chỉ số ổn định) nhưng lưới lông mu rỗng; bật: sợi y hệt `luoi`, tất định.
    let (tat, bat) = (p.luoi_theo(d.clone(), f.clone(), false), p.luoi_theo(d.clone(), f.clone(), true));
    assert_eq!((tat.len(), bat.len()), (BO_PHAN.len(), BO_PHAN.len()));
    let dem = |l: &[xuong_app::kieu::LuoiVe]| l.iter().map(|m| m.vi_tri.len()).sum::<usize>();
    assert_eq!((tat[8].vi_tri.len(), tat[8].phap.len(), tat[8].tam.len()), (0, 0, 0), "tắt: lưới lông mu phải rỗng");
    assert!(bat[8].vi_tri.len() >= 2400 * 6 && !bat[8].tam.is_empty(), "bật: {} đỉnh", bat[8].vi_tri.len());
    assert_eq!(bat[8], p.long_mu.luoi(&d, &f), "bật: sợi khác bản dựng");
    assert_eq!(bat[8], p.luoi_theo(d.clone(), f.clone(), true)[8], "bật hai lần khác nhau");
    assert_eq!(&tat[..8], &bat[..8], "tắt/bật không được đổi 8 lưới đầu");
    println!("đỉnh tất cả lưới: tắt {}, bật {} (lông mu {})", dem(&tat), dem(&bat), bat[8].vi_tri.len());
    assert_eq!(dem(&bat) - dem(&tat), bat[8].vi_tri.len());
    assert!(xuong_app::ngoai_hinh::vat_lieu(BoPhan::LongMu, &nh).is_none());
    assert!(xuong_app::canh::vat_lieu_cua(TangId::GanDa, 8, &nh, None).is_none());
    let (vl, _) = xuong_app::ghep::xuat_mat::vat_lieu(&nh);
    assert!(vl.iter().all(|v| v.ten != "long_mu"), "{:?}", vl.iter().map(|v| &v.ten).collect::<Vec<_>>());
}
