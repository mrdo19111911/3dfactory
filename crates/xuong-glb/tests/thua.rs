//! XUAT-1.5: accessor thưa — khứ hồi 1000 mảng ngẫu nhiên, crate gltf đọc khớp, cỡ BIN, GLB hỏng → Err.
use serde_json::json;
use xuong_glb::kieu::{tach, thua_thanh_dac, BoDem, Dich, GlbTho, KieuPhan, LoiGlb, Vec3};

/// Bộ sinh số giả ngẫu nhiên tất định (splitmix64).
struct Ngau(u64);
impl Ngau {
    fn u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn trong(&mut self, a: u32, b: u32) -> u32 {
        a + (self.u64() % (b - a + 1) as u64) as u32
    }
    fn thuc(&mut self) -> f64 { (self.u64() >> 11) as f64 / (1u64 << 53) as f64 }
    /// f32 hữu hạn bất kỳ (bit ngẫu nhiên, gồm -0, số dưới chuẩn); nửa số ca là số nhỏ "thật".
    fn f32(&mut self) -> f32 {
        if self.u64() % 2 == 0 {
            return (self.thuc() as f32 - 0.5) * 0.2;
        }
        loop {
            let x = f32::from_bits(self.u64() as u32);
            if x.is_finite() {
                return x;
            }
        }
    }
}

/// Mảng thưa thứ `i`: (số phần tử, chỉ số tăng ngặt, giá trị). Phủ u8 / u16 / u32 theo `i`.
fn sinh(r: &mut Ngau, i: usize) -> (u32, Vec<u32>, Vec<Vec3>) {
    let (n, ep_cuoi) = match i % 10 {
        9 => (r.trong(65_537, 80_000), true), // u32 cần chỉ số > 65535
        0 | 3 | 6 => (r.trong(1, 256), false),
        _ => (r.trong(257, 5000), true),
    };
    let mat_do = if i % 10 == 9 { 10f64.powf(-3.0 + r.thuc()) } else { 10f64.powf(-3.0 * r.thuc()) };
    let mut cs: Vec<u32> = (0..n).filter(|_| r.thuc() < mat_do).collect();
    if ep_cuoi && cs.last() != Some(&(n - 1)) {
        cs.push(n - 1);
    }
    if cs.is_empty() {
        cs.push(r.trong(0, n - 1));
    }
    let gt = cs.iter().map(|_| Vec3::new(r.f32(), r.f32(), r.f32())).collect();
    (n, cs, gt)
}

fn dac(n: u32, cs: &[u32], gt: &[Vec3]) -> Vec<Vec3> {
    let mut d = vec![Vec3::ZERO; n as usize];
    cs.iter().zip(gt).for_each(|(&i, &v)| d[i as usize] = v);
    d
}

fn bit(v: &[Vec3]) -> Vec<u32> { v.iter().flat_map(|x| x.to_array()).map(f32::to_bits).collect() }

/// So bằng f32: JSON (f64) đọc lại ép f32 phải ra đúng giá trị đã ghi.
fn min_max(d: &[Vec3]) -> (Vec<f32>, Vec<f32>) {
    let mn = (0..3).map(|j| d.iter().map(|v| v[j]).fold(f32::INFINITY, f32::min)).collect();
    let mx = (0..3).map(|j| d.iter().map(|v| v[j]).fold(f32::NEG_INFINITY, f32::max)).collect();
    (mn, mx)
}

fn so_thuc(v: &serde_json::Value) -> Vec<f32> { v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect() }

#[test]
fn khu_hoi_1000_mang_khop_tung_bit() {
    let mut r = Ngau(15);
    let mut dem_kieu = [0usize; 3];
    let mut co_toi_da = 0f64;
    for i in 0..1000 {
        let (n, cs, gt) = sinh(&mut r, i);
        let mut bo = BoDem::moi();
        assert_eq!(bo.them_thua(n, &cs, &gt, true).unwrap(), 0);
        let co = bo.co_bin();
        assert!(co <= cs.len() * 16 + 64, "mảng {i}: {co} byte cho {} phần tử", cs.len());
        co_toi_da = co_toi_da.max(co as f64 / cs.len() as f64);
        let t = tach(&bo.dong_goi(json!({ "asset": { "version": "2.0" } })).unwrap()).unwrap();
        let d = dac(n, &cs, &gt);
        assert_eq!(bit(&thua_thanh_dac(&t, 0).unwrap()), bit(&d), "mảng {i}");
        let ac = &t.json["accessors"][0];
        assert!(ac.get("bufferView").is_none());
        let (mn, mx) = min_max(&d);
        assert_eq!((so_thuc(&ac["min"]), so_thuc(&ac["max"])), (mn, mx), "min/max mảng {i}");
        match ac["sparse"]["indices"]["componentType"].as_u64().unwrap() {
            5121 => dem_kieu[0] += 1,
            5123 => dem_kieu[1] += 1,
            _ => dem_kieu[2] += 1,
        }
        assert!(t.json["bufferViews"].as_array().unwrap().iter().all(|v| v.get("target").is_none()));
    }
    println!("kiểu chỉ số u8/u16/u32 = {dem_kieu:?}; byte BIN / phần tử khác 0 lớn nhất = {co_toi_da:.2}");
    assert!(dem_kieu.iter().all(|&k| k >= 50), "{dem_kieu:?}");
}

#[test]
fn gltf_doc_nut_gat_thua_giong_het() {
    let mut r = Ngau(77);
    for i in 0..60 {
        let (n, cs, gt) = sinh(&mut r, i);
        let mut bo = BoDem::moi();
        let nen: Vec<f32> = (0..n * 3).map(|_| r.thuc() as f32).collect();
        let vt = bo.them_f32(&nen, KieuPhan::Vec3, Some(Dich::Dinh), true).unwrap();
        let ng = bo.them_thua(n, &cs, &gt, true).unwrap();
        let js = json!({
            "asset": { "version": "2.0" }, "scene": 0, "scenes": [{ "nodes": [0] }],
            "nodes": [{ "mesh": 0 }],
            "meshes": [{ "weights": [0.0], "primitives": [{
                "mode": 0, "attributes": { "POSITION": vt }, "targets": [{ "POSITION": ng }],
            }] }],
        });
        let g = bo.dong_goi(js).unwrap();
        let (tl, bd, _) = gltf::import_slice(&g).unwrap_or_else(|e| panic!("mảng {i}: {e}"));
        let p = tl.meshes().next().unwrap().primitives().next().unwrap();
        let rd = p.reader(|b| Some(&bd[b.index()]));
        let (vtg, _, _) = rd.read_morph_targets().next().unwrap();
        let doc: Vec<Vec3> = vtg.unwrap().map(Vec3::from_array).collect();
        assert_eq!(bit(&doc), bit(&dac(n, &cs, &gt)), "mảng {i}");
    }
}

#[test]
fn doc_nen_co_buffer_view_va_accessor_dac() {
    let mut bo = BoDem::moi();
    let nen: Vec<f32> = (0..15).map(|x| x as f32 + 0.25).collect();
    bo.them_f32(&nen, KieuPhan::Vec3, None, false).unwrap();
    let gt = [Vec3::new(9.0, 8.0, 7.0), Vec3::new(-1.0, -2.0, -3.0)];
    bo.them_thua(5, &[1, 4], &gt, false).unwrap();
    let mut t = tach(&bo.dong_goi(json!({ "asset": { "version": "2.0" } })).unwrap()).unwrap();
    let mut mong: Vec<Vec3> = nen.chunks_exact(3).map(Vec3::from_slice).collect();
    assert_eq!(thua_thanh_dac(&t, 0).unwrap(), mong);
    t.json["accessors"][1]["bufferView"] = json!(0);
    (mong[1], mong[4]) = (gt[0], gt[1]);
    assert_eq!(thua_thanh_dac(&t, 1).unwrap(), mong);
}

#[test]
fn ghi_sai_bao_err_va_khong_doi_bo_dem() {
    let v = Vec3::ONE;
    let mut bo = BoDem::moi();
    assert!(matches!(bo.them_thua(10, &[], &[], true), Err(LoiGlb::DauVaoSai(_))));
    assert!(matches!(bo.them_thua(10, &[3, 3], &[v, v], true), Err(LoiGlb::DauVaoSai(_))));
    assert!(matches!(bo.them_thua(10, &[4, 2], &[v, v], true), Err(LoiGlb::DauVaoSai(_))));
    assert!(matches!(bo.them_thua(10, &[10], &[v], true), Err(LoiGlb::DauVaoSai(_))));
    assert!(matches!(bo.them_thua(10, &[1, 2], &[v], true), Err(LoiGlb::DauVaoSai(_))));
    let nan = Vec3::new(0.0, f32::NAN, 0.0);
    assert_eq!(bo.them_thua(10, &[1, 2], &[v, nan], true), Err(LoiGlb::KhongHuuHan { vi_tri: 4 }));
    assert_eq!((bo.co_bin(), bo.so_view(), bo.so_accessor()), (0, 0, 0));
}

/// GLB mẫu: count 10, chỉ số u8 [1, 3, 7] ở view 0 (byte 0..3), giá trị ở view 1 (byte 4..40).
fn mau() -> GlbTho {
    let mut bo = BoDem::moi();
    bo.them_thua(10, &[1, 3, 7], &[Vec3::X, Vec3::Y, Vec3::Z], true).unwrap();
    tach(&bo.dong_goi(json!({ "asset": { "version": "2.0" } })).unwrap()).unwrap()
}

#[test]
fn glb_thua_hong_bao_err_khong_panic() {
    let g = mau();
    assert_eq!(thua_thanh_dac(&g, 0).unwrap()[7], Vec3::Z);
    let hong: Vec<(&str, Box<dyn Fn(&mut GlbTho)>)> = vec![
        ("chỉ số ngoài phạm vi", Box::new(|g| g.bin[2] = 200)),
        ("chỉ số không tăng", Box::new(|g| g.bin[1] = 1)),
        ("view giá trị thiếu byte", Box::new(|g| g.json["bufferViews"][1]["byteLength"] = json!(30))),
        ("view tràn BIN", Box::new(|g| g.json["bufferViews"][1]["byteOffset"] = json!(u64::MAX))),
        ("count nhỏ hơn chỉ số", Box::new(|g| g.json["accessors"][0]["count"] = json!(5))),
        ("sparse.count > count", Box::new(|g| g.json["accessors"][0]["sparse"]["count"] = json!(11))),
        ("sparse.count = 0", Box::new(|g| g.json["accessors"][0]["sparse"]["count"] = json!(0))),
        ("componentType chỉ số sai", Box::new(|g| g.json["accessors"][0]["sparse"]["indices"]["componentType"] = json!(5126))),
        ("componentType accessor sai", Box::new(|g| g.json["accessors"][0]["componentType"] = json!(5121))),
        ("thiếu values", Box::new(|g| _ = g.json["accessors"][0]["sparse"].as_object_mut().unwrap().remove("values"))),
        ("byteOffset khổng lồ", Box::new(|g| g.json["accessors"][0]["sparse"]["values"]["byteOffset"] = json!(u64::MAX))),
    ];
    for (ten, sua) in hong {
        let mut h = g.clone();
        sua(&mut h);
        assert!(matches!(thua_thanh_dac(&h, 0), Err(LoiGlb::Doc(_))), "{ten}: {:?}", thua_thanh_dac(&h, 0));
    }
    assert!(thua_thanh_dac(&g, 1).is_err());
}

#[test]
fn count_khong_lo_bao_err_nhanh_khong_cap_phat() {
    let bat_dau = std::time::Instant::now();
    let mut g = mau(); // thưa, không view nền: vượt trần 2^22 → QuaLon
    g.json["accessors"][0]["count"] = json!(u32::MAX);
    assert!(matches!(thua_thanh_dac(&g, 0), Err(LoiGlb::QuaLon(_))));
    g.json["accessors"][0]["count"] = json!((1u64 << 22) + 1); // vừa quá trần mới (mục 6)
    assert!(matches!(thua_thanh_dac(&g, 0), Err(LoiGlb::QuaLon(_))));
    let mut bo = BoDem::moi(); // có view nền 12 byte: count×12 vượt view → Doc
    bo.them_f32(&[1.0, 2.0, 3.0], KieuPhan::Vec3, None, false).unwrap();
    let mut t = tach(&bo.dong_goi(json!({ "asset": { "version": "2.0" } })).unwrap()).unwrap();
    t.json["accessors"][0]["count"] = json!(u32::MAX);
    assert!(matches!(thua_thanh_dac(&t, 0), Err(LoiGlb::Doc(_))));
    assert!(bat_dau.elapsed().as_millis() < 500, "{:?}", bat_dau.elapsed());
}
