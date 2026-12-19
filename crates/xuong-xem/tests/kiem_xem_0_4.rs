//! Kiểm độc lập XEM-0.4 (người kiểm, không phải tác giả) — phần A: lỗi 1 (lưới không skin dưới xương),
//! lỗi 2 (trần số khung hoạt ảnh), lỗi 3 (accessor thưa đúng / hỏng). GLB dựng bằng byte bằng bộ dựng RIÊNG ở đây.
use glam::{Mat4, Quat, Vec3};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::{Duration, Instant};
use xuong_xem::da::gan_da;
use xuong_xem::doc::doc_glb;
use xuong_xem::kieu::{LuoiRa, NhanVat};

/// min/max rộng cho mọi accessor POSITION (glTF bắt buộc có; bộ đọc không đối chiếu giá trị).
const MM: &str = r#","min":[-100,-100,-100],"max":[100,100,100]"#;

#[derive(Default)]
struct G {
    bin: Vec<u8>,
    views: Vec<String>,
    accs: Vec<String>,
}

impl G {
    fn view(&mut self, b: &[u8]) -> usize {
        while self.bin.len() % 4 != 0 {
            self.bin.push(0);
        }
        let o = self.bin.len();
        self.bin.extend_from_slice(b);
        self.views.push(format!(r#"{{"buffer":0,"byteOffset":{o},"byteLength":{}}}"#, b.len()));
        self.views.len() - 1
    }
    fn acc(&mut self, j: String) -> usize {
        self.accs.push(j);
        self.accs.len() - 1
    }
    fn f(&mut self, v: &[f32], kieu: &str, n: usize, them: &str) -> usize {
        let vi = self.view(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>());
        self.acc(format!(r#"{{"bufferView":{vi},"componentType":5126,"count":{n},"type":"{kieu}"{them}}}"#))
    }
    fn glb(&self, than: &str) -> Vec<u8> {
        let mut bin = self.bin.clone();
        bin.resize(bin.len().div_ceil(4).max(1) * 4, 0);
        let (v, a) = (self.views.join(","), self.accs.join(","));
        let mut j = format!(r#"{{"asset":{{"version":"2.0"}},{than},"buffers":[{{"byteLength":{}}}],"bufferViews":[{v}],"accessors":[{a}]}}"#, bin.len()).into_bytes();
        j.resize(j.len().div_ceil(4) * 4, b' ');
        let mut r = b"glTF".to_vec();
        for x in [2u32, (28 + j.len() + bin.len()) as u32, j.len() as u32] {
            r.extend_from_slice(&x.to_le_bytes());
        }
        let dai = (bin.len() as u32).to_le_bytes();
        r.extend([&b"JSON"[..], &j[..], &dai[..], &b"BIN\0"[..], &bin[..]].concat());
        r
    }
}

/// Ghi ra tệp tạm của riêng test, đọc trong catch_unwind (Err(()) = panic), rồi bỏ tệp tạm vừa ghi.
fn doc(ten: &str, b: &[u8]) -> Result<Result<NhanVat, String>, ()> {
    let p = std::env::temp_dir().join(format!("kx04a_{ten}_{}.glb", std::process::id()));
    std::fs::write(&p, b).unwrap();
    let kq = catch_unwind(AssertUnwindSafe(|| doc_glb(&p))).map_err(|_| ());
    let _ = std::fs::remove_file(&p);
    kq
}

// ---------------- Lỗi 1 ----------------
const TG: [f32; 9] = [0., 0., 0., 0.1, 0., 0., 0., 0.1, 0.05];

/// 9 nút: 0 khung(không joint) → 1 x0 → 2 x1 → 3 x2; 4 lưới có skin; 5 "con" (lưới, con của x1);
/// 6 "trung" (không joint, con của x1) → 7 "chau" (lưới, co giãn không đều); 8 "tu_do" (lưới, gốc cảnh).
fn cuc_bo() -> (Vec<Mat4>, Vec<Option<usize>>) {
    let d = |x, y, z| Mat4::from_translation(Vec3::new(x, y, z));
    let l = vec![
        d(0.2, 0., -0.1) * Mat4::from_rotation_z(30f32.to_radians()),
        d(0., 1., 0.),
        d(0., 0.5, 0.) * Mat4::from_rotation_x(20f32.to_radians()),
        d(0., 0.4, 0.),
        Mat4::IDENTITY,
        d(0.1, 0.05, 0.02) * Mat4::from_rotation_y(45f32.to_radians()),
        d(0., 0.1, 0.1) * Mat4::from_rotation_z(30f32.to_radians()),
        d(0.05, 0., 0.) * Mat4::from_rotation_x(10f32.to_radians()) * Mat4::from_scale(Vec3::new(2., 0.5, 1.)),
        d(3., 0., 0.),
    ];
    (l, vec![None, Some(0), Some(1), Some(2), None, Some(2), Some(2), Some(6), None])
}

fn the_gioi(l: &[Mat4], cha: &[Option<usize>], i: usize) -> Mat4 {
    cha[i].map_or(Mat4::IDENTITY, |c| the_gioi(l, cha, c)) * l[i]
}

fn glb_l1(ibm_dung: bool) -> Vec<u8> {
    let (l, cha) = cuc_bo();
    let mut g = G::default();
    let p0 = g.f(&[0., 1., 0., 0., 1.5, 0., 0.1, 1.9, 0.], "VEC3", 3, MM);
    let jv = g.view(&[0u16, 0, 0, 0, 1, 0, 0, 0, 1, 2, 0, 0].iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>());
    let j0 = g.acc(format!(r#"{{"bufferView":{jv},"componentType":5123,"count":3,"type":"VEC4"}}"#));
    let w0 = g.f(&[1., 0., 0., 0., 1., 0., 0., 0., 0.5, 0.5, 0., 0.], "VEC4", 3, "");
    let ibm: Vec<f32> = [1, 2, 3]
        .iter()
        .flat_map(|&k| if ibm_dung { the_gioi(&l, &cha, k).inverse() } else { Mat4::IDENTITY }.to_cols_array())
        .collect();
    let ibm = g.f(&ibm, "MAT4", 3, "");
    let p1 = g.f(&TG, "VEC3", 3, MM);
    let ten = ["khung", "x0", "x1", "x2", "da", "con", "trung", "chau", "tu_do"];
    let con = [r#","children":[1]"#, r#","children":[2]"#, r#","children":[3,5,6]"#, "", "", "", r#","children":[7]"#, "", ""];
    let them = ["", "", "", "", r#","mesh":0,"skin":0"#, r#","mesh":1"#, "", r#","mesh":1"#, r#","mesh":1"#];
    let nut: Vec<String> = (0..9).map(|i| format!(r#"{{"name":"{}",{}{}{}}}"#, ten[i], format!(r#""matrix":{:?}"#, l[i].to_cols_array()), con[i], them[i])).collect();
    g.glb(&format!(
        r#""scene":0,"scenes":[{{"nodes":[0,4,8]}}],"nodes":[{}],"skins":[{{"joints":[1,2,3],"inverseBindMatrices":{ibm}}}],
"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{p0},"JOINTS_0":{j0},"WEIGHTS_0":{w0}}}}}]}},
{{"primitives":[{{"attributes":{{"POSITION":{p1}}}}}]}}]"#,
        nut.join(",")
    ))
}

/// Đỉnh mong đợi khi thay biến đổi cục bộ của nút `nut_doi` bằng `l_moi` (tự tính từ cây nút).
fn mong(ibm_dung: bool, nut_doi: usize, l_moi: Mat4) -> Vec<Vec3> {
    let (mut l, cha) = cuc_bo();
    let ibm: Vec<Mat4> = [1, 2, 3].iter().map(|&k| if ibm_dung { the_gioi(&l, &cha, k).inverse() } else { Mat4::IDENTITY }).collect();
    l[nut_doi] = l_moi;
    let w = |k: usize| the_gioi(&l, &cha, k);
    let s = |j: usize, p: Vec3| (w(j + 1) * ibm[j]).transform_point3(p);
    let mut r = vec![s(0, Vec3::Y), s(1, Vec3::new(0., 1.5, 0.)), (s(1, Vec3::new(0.1, 1.9, 0.)) + s(2, Vec3::new(0.1, 1.9, 0.))) * 0.5];
    for k in [5, 7, 8] {
        r.extend(TG.chunks_exact(3).map(|p| w(k).transform_point3(Vec3::from_slice(p))));
    }
    r
}

fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| (*x - *y).length()).fold(0.0, f32::max)
}

#[test]
fn l1_luoi_khong_skin_di_theo_xuong() {
    let (l, cha) = cuc_bo();
    for ibm_dung in [true, false] {
        let nv = doc(&format!("l1_{ibm_dung}"), &glb_l1(ibm_dung)).expect("không panic").expect("đọc được");
        assert_eq!((nv.dinh.len(), nv.xuong.len()), (12, 3));
        let vi = |t: &str| nv.xuong.iter().position(|x| x.ten == t).unwrap();
        let mut ra = LuoiRa::default();
        gan_da(&nv, &nv.tu_the_nghi(), &mut ra);
        let l_nghi = lech(&ra.dinh, &mong(ibm_dung, 0, l[0]));
        // Tư thế A: xoay x1 thêm 90° quanh z (nhân trước xoay cục bộ).
        let rz = Quat::from_rotation_z(90f32.to_radians());
        let mut tt = nv.tu_the_nghi();
        tt.cuc_bo[vi("x1")].r = rz * tt.cuc_bo[vi("x1")].r;
        gan_da(&nv, &tt, &mut ra);
        let la = Mat4::from_translation(Vec3::new(0., 0.5, 0.)) * Mat4::from_quat(rz) * Mat4::from_rotation_x(20f32.to_radians());
        let l_a = lech(&ra.dinh, &mong(ibm_dung, 2, la));
        let dich_con = (ra.dinh[3] - mong(ibm_dung, 0, l[0])[3]).length();
        // Tư thế B: xoay x0 (gốc, có cha không-joint "khung") 90° quanh x thế giới, quanh chính gốc xương.
        let rx = Quat::from_rotation_x(90f32.to_radians());
        let mut tt = nv.tu_the_nghi();
        tt.cuc_bo[vi("x0")].r = rx * tt.cuc_bo[vi("x0")].r;
        gan_da(&nv, &tt, &mut ra);
        let w0 = the_gioi(&l, &cha, 1);
        let t = w0.w_axis.truncate();
        let w0_moi = Mat4::from_translation(t) * Mat4::from_quat(rx) * Mat4::from_translation(-t) * w0;
        let l_b = lech(&ra.dinh, &mong(ibm_dung, 1, l[0].inverse() * w0_moi));
        let tu_do = lech(&ra.dinh[9..], &mong(ibm_dung, 0, l[0])[9..]);
        println!("[L1] ibm_dung={ibm_dung}: nghỉ {l_nghi:e} | xoay x1 {l_a:e} (đỉnh con dời {dich_con:.3} m) | xoay x0 {l_b:e} | tu_do dời {tu_do:e}");
        assert!(l_nghi <= 1e-5 && l_a <= 1e-5 && l_b <= 1e-5 && tu_do <= 1e-6);
        assert!(dich_con > 0.05, "đỉnh lưới con phải thật sự di chuyển");
    }
}

// ---------------- Lỗi 2 ----------------
/// Một joint + tam giác có skin + một hoạt ảnh: mỗi phần tử của `moc` là một kênh (dời / co / xoay luân phiên).
fn glb_l2(moc: &[Vec<f32>]) -> Vec<u8> {
    let mut g = G::default();
    let p = g.f(&TG, "VEC3", 3, MM);
    let jv = g.view(&[0u8; 24]);
    let j = g.acc(format!(r#"{{"bufferView":{jv},"componentType":5123,"count":3,"type":"VEC4"}}"#));
    let w = g.f(&[1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.], "VEC4", 3, "");
    let (mut sm, mut kn) = (vec![], vec![]);
    for (k, m) in moc.iter().enumerate() {
        let (lo, hi) = (m.iter().copied().fold(f32::MAX, f32::min), m.iter().copied().fold(f32::MIN, f32::max));
        let vao = g.f(m, "SCALAR", m.len(), &format!(r#","min":[{lo}],"max":[{hi}]"#));
        let (duong, so, kieu) = [("translation", 3, "VEC3"), ("scale", 3, "VEC3"), ("rotation", 4, "VEC4")][k % 3];
        let gt: Vec<f32> = m.iter().flat_map(|_| [0., 0., 0., 1.][4 - so..].to_vec()).map(|x| if so == 3 { 1.0 } else { x }).collect();
        let ra = g.f(&gt, kieu, m.len(), "");
        sm.push(format!(r#"{{"input":{vao},"output":{ra}}}"#));
        kn.push(format!(r#"{{"sampler":{k},"target":{{"node":0,"path":"{duong}"}}}}"#));
    }
    g.glb(&format!(
        r#""scene":0,"scenes":[{{"nodes":[0,1]}}],"nodes":[{{"name":"x"}},{{"mesh":0,"skin":0}}],"skins":[{{"joints":[0]}}],
"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{p},"JOINTS_0":{j},"WEIGHTS_0":{w}}}}}]}}],
"animations":[{{"name":"a","samplers":[{}],"channels":[{}]}}]"#,
        sm.join(","), kn.join(",")
    ))
}

fn deu(n: usize, buoc: f64) -> Vec<f32> {
    (0..n).map(|k| (k as f64 * buoc) as f32).collect()
}

/// (tên, kênh, mong Err?) → in kết quả; trả (Ok/Err, thời gian, số khung).
fn chay_l2(ten: &str, moc: Vec<Vec<f32>>) -> (Result<(f32, usize), String>, Duration) {
    let b = glb_l2(&moc);
    let t0 = Instant::now();
    let kq = doc(ten, &b).unwrap_or_else(|_| panic!("{ten}: PANIC"));
    let tg = t0.elapsed();
    let kq = kq.map(|nv| (nv.hoat_anh[0].fps, nv.hoat_anh[0].so_khung));
    println!("[L2] {ten}: {tg:?} → {:?}", kq.as_ref().map_err(|e| e.chars().take(120).collect::<String>()));
    (kq, tg)
}

#[test]
fn l2_tran_so_khung() {
    for (ten, moc) in [("moc_lac_1e6", vec![vec![0., 1., 1e6]]), ("moc_lac_1e6_hai_kenh", vec![deu(31, 1. / 30.), vec![0., 1e6]])] {
        let (kq, tg) = chay_l2(ten, moc);
        assert!(kq.is_err() && tg < Duration::from_secs(1), "{ten}");
    }
    let (kq, _) = chay_l2("dai_60s_30fps", vec![deu(1801, 1. / 30.)]);
    assert_eq!(kq.unwrap(), (30.0, 1801));
    let (kq, _) = chay_l2("tran_dung_100000", vec![deu(100_000, 1.)]);
    assert_eq!(kq.unwrap(), (1.0, 100_000));
    let (kq, tg) = chay_l2("tran_vuot_100001", vec![deu(100_001, 1.)]);
    assert!(kq.is_err() && tg < Duration::from_secs(1));
    let (kq, _) = chay_l2("fps_1000", vec![deu(11, 1e-3)]);
    assert_eq!(kq.unwrap().0, 1000.0);
    let (kq, tg) = chay_l2("fps_1001", vec![deu(11, 1. / 1001.)]);
    assert!(kq.is_err() && tg < Duration::from_secs(1));
}

#[test]
fn l2_buoc_1e6_khong_cap_phat_lon() {
    // Yêu cầu XEM-0.4: bước 1e-6 s → Err. Ghi lại thực tế; tối thiểu phải nhanh và không ra nhiều khung.
    let mut ok = vec![];
    for (ten, moc) in [("buoc_1us_1001_moc", vec![deu(1001, 1e-6)]), ("buoc_1us_hai_kenh", vec![vec![0., 1e-6], vec![1., 1. + 1e-6]])] {
        let (kq, tg) = chay_l2(ten, moc);
        assert!(tg < Duration::from_secs(1));
        if let Ok((_, so)) = kq {
            assert!(so <= 100, "{ten}: {so} khung");
            ok.push(ten);
        }
    }
    assert!(ok.is_empty(), "bước 1e-6 s đọc ra Ok thay vì Err: {ok:?}");
}

#[test]
fn l2_buoc_moc_lon_khong_panic() {
    // Bước đều 60 s → fps = 1/60 bị làm tròn thành 0 → thời điểm khung 0/0 = NaN.
    for (ten, moc) in [("buoc_60s", vec![vec![0., 60., 120.]]), ("buoc_100s_2_moc", vec![vec![0., 100.]])] {
        let (kq, _) = chay_l2(ten, moc);
        let (fps, so) = kq.expect("đọc được");
        assert!(fps > 0.0 && so >= 1, "{ten}: fps {fps}");
    }
}

// ---------------- Lỗi 3 ----------------
/// Lưới một tam giác; POSITION là accessor thưa viết sẵn bởi `thua(g)`.
fn glb_l3(thua: impl FnOnce(&mut G) -> String) -> Vec<u8> {
    let mut g = G::default();
    let a = thua(&mut g);
    let p = g.acc(a);
    g.glb(&format!(r#""scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{p}}}}}]}}]"#))
}

/// Accessor VEC3 count 3: `nen` = có bufferView nền; chỉ số kiểu `ct` (5121/5123/5125); các lệch / count cố ý.
fn thua(g: &mut G, nen: bool, ct: u32, cs: &[u32], gt: &[f32], lech_cs: usize, lech_gt: usize, so: usize) -> String {
    let nen_j = if nen { format!(r#""bufferView":{},"#, g.view(&[0., 0., 0., 1., 0., 0., 0., 1., 0.].iter().flat_map(|x: &f32| x.to_le_bytes()).collect::<Vec<u8>>())) } else { String::new() };
    let b: Vec<u8> = cs.iter().flat_map(|&x| match ct { 5121 => vec![x as u8], 5123 => (x as u16).to_le_bytes().to_vec(), _ => x.to_le_bytes().to_vec() }).collect();
    let vi = g.view(&b);
    let vv = g.view(&gt.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>());
    format!(
        r#"{{{nen_j}"componentType":5126,"count":3,"type":"VEC3"{MM},"sparse":{{"count":{so},"indices":{{"bufferView":{vi},"byteOffset":{lech_cs},"componentType":{ct}}},"values":{{"bufferView":{vv},"byteOffset":{lech_gt}}}}}}}"#
    )
}

#[test]
fn l3_thua_dung_va_hong() {
    let nv = doc("l3_nen", &glb_l3(|g| thua(g, true, 5121, &[2], &[0., 2., 0.], 0, 0, 1))).unwrap().expect("thưa có nền");
    assert_eq!(nv.dinh, vec![Vec3::ZERO, Vec3::X, Vec3::new(0., 2., 0.)]);
    let nv = doc("l3_khong_nen", &glb_l3(|g| thua(g, false, 5125, &[0, 2], &[5., 0., 0., 0., 0., 7.], 0, 0, 2))).unwrap().expect("thưa không nền");
    assert_eq!(nv.dinh, vec![Vec3::new(5., 0., 0.), Vec3::ZERO, Vec3::new(0., 0., 7.)]);
    let v6 = [0., 1., 0., 0., 2., 0.];
    let hong: Vec<(&str, Box<dyn FnOnce(&mut G) -> String>)> = vec![
        ("cs_tran_lech", Box::new(move |g| thua(g, true, 5123, &[1, 2], &v6, 2, 0, 2))),
        ("cs_tran_count", Box::new(move |g| thua(g, false, 5121, &[1], &v6, 0, 0, 2))),
        ("gt_tran_lech", Box::new(move |g| thua(g, true, 5125, &[1, 2], &v6, 0, 4, 2))),
        ("cs_bang_count", Box::new(move |g| thua(g, true, 5123, &[1, 3], &v6, 0, 0, 2))),
        ("cs_rat_lon", Box::new(move |g| thua(g, false, 5125, &[0, 4_000_000_000], &v6, 0, 0, 2))),
        ("count_thua_4_gt_3", Box::new(move |g| thua(g, true, 5123, &[0, 1, 2, 2], &[0.; 12], 0, 0, 4))),
        ("count_thua_khong_lo", Box::new(move |g| thua(g, false, 5123, &[0, 1], &v6, 0, 0, 4_000_000_000))),
        ("cs_khong_tang", Box::new(move |g| thua(g, true, 5123, &[2, 1], &v6, 0, 0, 2))),
        ("view_khong_ton_tai", Box::new(move |g| thua(g, true, 5123, &[1], &v6, 0, 0, 1).replacen(r#""indices":{"bufferView":1"#, r#""indices":{"bufferView":99"#, 1))),
        ("kieu_cs_sai", Box::new(move |g| thua(g, true, 5126, &[1], &v6, 0, 0, 1))),
        ("position_vec2", Box::new(|g| format!(r#"{{"bufferView":{},"componentType":5126,"count":3,"type":"VEC2","min":[0,0],"max":[1,1]}}"#, g.view(&[0u8; 24])))),
    ];
    for (ten, f) in hong {
        let t0 = Instant::now();
        let kq = doc(ten, &glb_l3(f)).unwrap_or_else(|_| panic!("{ten}: PANIC"));
        println!("[L3] {ten}: {:?} → {:?}", t0.elapsed(), kq.as_ref().map(|_| "Ok").map_err(|e| e.chars().take(110).collect::<String>()));
        assert!(kq.is_err() && t0.elapsed() < Duration::from_secs(1), "{ten}: phải Err");
    }
}
