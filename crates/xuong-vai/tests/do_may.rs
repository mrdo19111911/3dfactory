//! Đồ đã may sẵn (`do_may`): tệp giả nhỏ tính tay, tệp hỏng, so với Python trên cặp tệp thật, đo thời gian.
//! Đáp án Python: `python xuong/_thu/do_may/dap_an.py`. Đo: `-- --ignored --nocapture`.
#[allow(dead_code)]
mod chung_vua;

use chung_vua::{glb::DocGlbTho, goc_du_an, nap_than_a};
use std::path::{Path, PathBuf};
use std::time::Instant;
use xuong_kieu::kieu::phap_tuyen;
use xuong_vai::do_may::{doc_gan, tam_da, DoMay, K};
use xuong_vai::kieu::{Anh, BoDo, Da, LoaiManh, Manh, Vec3};

/// Tệp `.gan` giả: `hang` = các ô (đỉnh thân, trọng số thô) của từng đỉnh đồ, ô thiếu điền (0, 0).
fn ghi_gan(loai: &[u8], da_an: &[u8], de_giay: f32, hang: &[Vec<(u16, u16)>]) -> Vec<u8> {
    let mut b = b"GANDO001".to_vec();
    for n in [loai.len(), hang.len(), da_an.len(), K] {
        b.extend((n as u32).to_le_bytes());
    }
    b.extend(de_giay.to_le_bytes());
    b.extend(loai.iter().chain(da_an));
    let o = |h: &Vec<(u16, u16)>, i: usize| h.get(i).copied().unwrap_or_default();
    hang.iter().for_each(|h| (0..K).for_each(|i| b.extend(o(h, i).0.to_le_bytes())));
    hang.iter().for_each(|h| (0..K).for_each(|i| b.extend(o(h, i).1.to_le_bytes())));
    b
}

/// Thân 4 đỉnh; đồ 2 mảnh: mảnh ôm 2 đỉnh, mảnh cứng 1 đỉnh.
fn nho() -> (Vec<u8>, BoDo, Da, Vec<Vec3>) {
    let gan = ghi_gan(&[0, 2], &[1, 1, 1, 0], 0.02, &[vec![(0, 1), (1, 1)], vec![(1, 3), (2, 1)], vec![(3, 65535)]]);
    let manh = |ten: &str, dinh: Vec<Vec3>| Manh { ten: ten.into(), dinh, ..Default::default() };
    let bo = BoDo { manh: vec![manh("ao", vec![Vec3::new(0.1, 0.2, 0.3), Vec3::ONE]), manh("giay", vec![Vec3::new(-1.0, 0.5, 0.0)])], ..Default::default() };
    // đỉnh 3 nghe 10 xương, trọng số 10, 9, …, 1 (/55)
    let da = Da {
        con_tro: vec![0, 1, 2, 4, 14],
        xuong: [vec![0, 1, 0, 2], (0..10).collect()].concat(),
        trong_so: [vec![1.0, 1.0, 0.5, 0.5], (1..=10).rev().map(|i| i as f32 / 55.0).collect()].concat(),
    };
    (gan, bo, da, vec![Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z])
}

/// Đồ giả `n_do` đỉnh trên thân `n_than` đỉnh, mỗi đỉnh nghe `K` đỉnh thân rải quanh một chỗ.
fn lon(n_do: usize, n_than: usize) -> (DoMay, Vec<Vec3>) {
    let mut h = 12345u32;
    let mut so = |n: usize| {
        h = h.wrapping_mul(1664525).wrapping_add(1013904223);
        (h >> 8) as usize % n
    };
    let diem = |so: &mut dyn FnMut(usize) -> usize| Vec3::new(so(1000) as f32 - 500.0, so(2000) as f32, so(1000) as f32 - 500.0) * 1e-3;
    let than: Vec<Vec3> = (0..n_than).map(|_| diem(&mut so)).collect();
    let dinh = (0..n_do).map(|_| diem(&mut so)).collect();
    let hang: Vec<_> = (0..n_do).map(|_| { let a = so(n_than); (0..K).map(|_| (((a + so(2000)) % n_than) as u16, 1 + so(2000) as u16)).collect() }).collect();
    let gan = doc_gan(&ghi_gan(&[0], &vec![0; n_than], 0.0, &hang)).expect("đọc .gan giả");
    let da = Da { con_tro: (0..=n_than as u32).collect(), xuong: vec![0; n_than], trong_so: vec![1.0; n_than] };
    let bo = BoDo { manh: vec![Manh { dinh, ..Default::default() }], ..Default::default() };
    (DoMay::moi(bo, gan, &da).expect("ghép"), than)
}

fn bit(d: &[Vec3]) -> Vec<[u32; 3]> {
    d.iter().map(|p| p.to_array().map(f32::to_bits)).collect()
}

fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(p, q)| p.distance(*q)).fold(0.0, f32::max)
}

#[test]
fn than_nho_tinh_tay() {
    let (gan, bo, da, goc) = nho();
    let may = DoMay::moi(bo.clone(), doc_gan(&gan).expect("đọc"), &da).expect("ghép");
    assert_eq!((may.gan.de_giay, &may.gan.loai[..]), (0.02, &[LoaiManh::Om, LoaiManh::Cung][..]));
    assert_eq!((may.bo.manh[0].loai, may.bo.manh[1].loai), (LoaiManh::Om, LoaiManh::Cung));
    let doi = [Vec3::X, Vec3::Y * 2.0, Vec3::Z * 4.0, -Vec3::ONE];
    let moi: Vec<Vec3> = goc.iter().zip(doi).map(|(g, d)| *g + d).collect();
    let dinh = may.dinh_moi(&moi, &goc);
    assert!(lech(&dinh, &[Vec3::new(0.6, 1.2, 0.3), Vec3::new(1.0, 2.5, 2.0), Vec3::new(-2.0, -0.5, -1.0)]) < 1e-6, "{dinh:?}");
    let b = may.bo_o(&dinh);
    assert_eq!((&b.manh[0].dinh[..], &b.manh[1].dinh[..]), (&dinh[..2], &dinh[2..]));
    assert_eq!((&b.manh[0].da, &b.manh[0].ten), (&may.bo.manh[0].da, &bo.manh[0].ten));
    let [ao, giay] = [0, 1].map(|i| may.bo.manh[i].da.clone().expect("có da"));
    ao.kiem(2, 10).expect("da áo");
    giay.kiem(1, 10).expect("da giày");
    assert_eq!((ao.hang(0), ao.hang(1)), ((&[0, 1][..], &[0.5, 0.5][..]), (&[1, 0, 2][..], &[0.75, 0.125, 0.125][..])));
    // 10 xương → giữ 8 lớn nhất (10…3, tổng 52)
    assert_eq!(giay.hang(0).0, [0, 1, 2, 3, 4, 5, 6, 7]);
    assert!(giay.hang(0).1.iter().zip(1..).all(|(w, i)| (w - (11 - i) as f32 / 52.0).abs() < 1e-6));
    assert_eq!(tam_da(&[[0, 1, 2], [0, 2, 3]], &may.gan.da_an), [[0, 2, 3]], "chỉ bỏ tam giác có cả ba đỉnh ẩn");
}

#[test]
fn than_khong_doi_va_tinh_tien() {
    let (may, than) = lon(5003, 4001);
    let goc = &may.bo.manh[0].dinh;
    assert_eq!(bit(&may.dinh_moi(&than, &than)), bit(goc), "thân không đổi: đồ trùng từng bit");
    let t = Vec3::new(0.3, -0.2, 0.5);
    let [moi, can] = [&than, goc].map(|d| d.iter().map(|p| *p + t).collect::<Vec<_>>());
    let l = lech(&may.dinh_moi(&moi, &than), &can);
    assert!(l < 1e-6, "thân tịnh tiến: đồ lệch {l} m");
}

#[test]
fn tep_hong() {
    let (tot, bo, da, _) = nho();
    let sua = |cho: usize, b: &[u8]| { let mut t = tot.clone(); t[cho..cho + b.len()].copy_from_slice(b); t };
    let (da_an, cot) = (28 + 2, 28 + 2 + 4);
    let w = cot + 2 * 3 * K;
    let ca = [
        (sua(0, b"GANDO002"), "GANDO001"),
        (sua(8, &3u32.to_le_bytes()), "byte"),
        (sua(12, &u32::MAX.to_le_bytes()), "byte"),
        (sua(20, &4u32.to_le_bytes()), "k = 4"),
        (sua(24, &f32::NAN.to_le_bytes()), "đế giày"),
        (sua(24, &(-0.01f32).to_le_bytes()), "đế giày"),
        (sua(28, &[3]), "loại mảnh"),
        (sua(da_an + 1, &[2]), "da_an của đỉnh thân 1"),
        (sua(cot + 2 * K, &4u16.to_le_bytes()), "đỉnh đồ 1 nghe đỉnh thân 4"),
        (sua(w + 2 * 2 * K, &[0, 0]), "đỉnh đồ 2 có tổng trọng số bằng 0"),
        ([&tot[..], &[0]].concat(), "byte"),
    ];
    for (b, chu) in ca {
        let e = doc_gan(&b).expect_err(chu);
        assert!(e.contains(chu), "{e} (cần có: {chu})");
    }
    (0..tot.len()).for_each(|n| assert!(doc_gan(&tot[..n]).is_err(), "cụt còn {n} byte"));
    let gan = doc_gan(&tot).expect("tệp tốt");
    let it = BoDo { manh: bo.manh[..1].to_vec(), ..Default::default() };
    assert!(DoMay::moi(it, gan.clone(), &da).expect_err("thiếu mảnh").contains("1 mảnh"));
    assert!(DoMay::moi(bo, gan, &Da { con_tro: vec![0; 4], ..Default::default() }).expect_err("thân khác").contains("thân có 3 đỉnh"));
}

/// Tệp f32 little-endian → đỉnh; None + lý do khi thiếu tệp.
fn doc_dinh(p: &Path) -> Option<Vec<Vec3>> {
    let b = std::fs::read(p).map_err(|e| println!("BỎ QUA: {}: {e}", p.display())).ok()?;
    let so: Vec<f32> = b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    Some(so.chunks_exact(3).map(Vec3::from_slice).collect())
}

fn xuong() -> PathBuf {
    goc_du_an().join("xuong")
}

#[test]
fn so_voi_python() {
    let Some(nv) = nap_than_a() else { return };
    let Some(than) = doc_dinh(&xuong().join("_thu/ao2/dang_v12/than.bin")) else { return };
    let than: Vec<&[Vec3]> = than[71980..].chunks_exact(nv.dinh.len()).collect();
    println!("thân mặc định của app so với lúc xuất: lệch {:.6} mm", 1000.0 * lech(&nv.dinh, than[0]));
    for id in ["bo_cong_so", "do_chien"] {
        let kho = xuong().join("do_mac");
        if !kho.join(format!("{id}.gan")).exists() {
            println!("BỎ QUA {id}: chưa có tệp .gan trong {}", kho.display());
            continue;
        }
        let may = DoMay::mo(&kho, id, &DocGlbTho, nv.da.as_ref().expect("da")).expect("mở đồ");
        let goc: Vec<Vec3> = may.bo.manh.iter().flat_map(|m| m.dinh.clone()).collect();
        assert_eq!(may.dinh_moi(&nv.dinh, &nv.dinh), goc, "{id}: thân không đổi");
        may.bo.manh.iter().for_each(|m| m.da.as_ref().expect("da").kiem(m.dinh.len(), nv.khung.xuong.len()).expect(&m.ten));
        let Some(dap) = doc_dinh(&xuong().join(format!("_thu/do_may/{id}.bin"))) else { continue };
        for ((ten, t), d) in ["eo–hông", "eo–hông ×2", "mũm mĩm", "chân dài"].iter().zip(&than[1..]).zip(dap.chunks_exact(goc.len())) {
            let (l, xa) = (lech(&may.dinh_moi(t, &nv.dinh), d), lech(d, &goc));
            println!("{id} {ten}: {} đỉnh, lệch Python tối đa {:.5} mm (đồ dời tối đa {:.0} mm)", goc.len(), 1000.0 * l, 1000.0 * xa);
            assert!(l < 1e-4, "{id} {ten}: lệch Python {l} m");
        }
    }
}

/// Giữa và xấu nhất của `n` lần chạy (ms).
fn do_ms<T>(n: usize, mut f: impl FnMut() -> T) -> String {
    let mut t: Vec<f64> = (0..n).map(|_| { let t = Instant::now(); std::hint::black_box(f()); t.elapsed().as_secs_f64() * 1e3 }).collect();
    t.sort_by(f64::total_cmp);
    format!("{:.2} (xấu nhất {:.2})", t[n / 2], t[n - 1])
}

#[test]
#[ignore = "đo thời gian: chạy riêng, máy rảnh"]
fn do_thoi_gian() {
    let (may, than) = lon(40_000, 36_030);
    let moi: Vec<Vec3> = than.iter().map(|p| *p * 1.1).collect();
    let giua = |may: &DoMay| do_ms(200, || may.dinh_moi(&moi, &than));
    println!("giả 40.000 đỉnh × {K}: dinh_moi {} ms", giua(&may));
    let Some(nv) = nap_than_a() else { return };
    let (kho, da) = (xuong().join("do_mac"), nv.da.as_ref().expect("da"));
    for id in ["bo_cong_so", "do_chien"] {
        let Ok(b) = std::fs::read(kho.join(format!("{id}.gan"))) else { println!("BỎ QUA {id}: chưa có .gan"); continue };
        let anh = std::fs::read(kho.join(format!("{id}.glb"))).expect("glb");
        let mut may = DoMay::mo(&kho, id, &DocGlbTho, da).expect("mở");
        let (bo, gan) = (may.bo.clone(), may.gan.clone());
        may.bo.anh = vec![Anh::Ma { byte: anh, mime: "image/png".into() }].into(); // bộ đọc của test không lấy ảnh
        let (dinh, mut phap) = (may.dinh_moi(&moi, &than), Vec::new());
        let tam: Vec<[u32; 3]> = bo.manh.iter().scan(0, |o, m| { let d = *o; *o += m.dinh.len() as u32; Some(m.tam.iter().map(move |t| t.map(|i| i + d))) }).flatten().collect();
        println!("{id}: {} đỉnh, {} tam giác; mỗi bước kéo: dinh_moi {} ms, phap_tuyen {} ms, tam_da {} ms; bo_o {} ms; một lần: doc_gan {} ms, da {} ms",
            dinh.len(), tam.len(), giua(&may), do_ms(50, || phap_tuyen(&dinh, &tam, &mut phap)), do_ms(50, || tam_da(&nv.tam, &may.gan.da_an)),
            do_ms(20, || may.bo_o(&dinh)), do_ms(10, || doc_gan(&b)), do_ms(10, || DoMay::moi(bo.clone(), gan.clone(), da)));
    }
}
