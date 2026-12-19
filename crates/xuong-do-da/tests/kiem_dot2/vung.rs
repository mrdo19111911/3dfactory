//! DA-3.2 (vung.rs): họ xương, độ dọc trục, tam giác của đoạn. Oracle tự viết từ định nghĩa Python + đáp án.

use super::chung::*;
use xuong_do_da::vung::*;
use xuong_kieu::kieu::*;

/// Họ xương theo ĐỊNH NGHĨA Python `_ho` (viết lại độc lập).
fn ho_py(cha: &[Option<usize>], lop: &[LopXuong], i: usize) -> Vec<bool> {
    let b = cha.len();
    let mut ho = vec![false; b];
    ho[i] = true;
    let c = cha[i];
    for j in i + 1..b {
        if let Some(p) = cha[j] {
            if ho[p] || (Some(p) == c && lop[j] != LopXuong::Chinh) {
                ho[j] = true;
            }
        }
    }
    if let Some(c) = c {
        ho[c] = true;
    }
    ho
}

fn khung_ngau(hat: u64, n: usize) -> (BoKhung, Vec<Option<usize>>, Vec<LopXuong>) {
    let mut r = Ngau(hat | 1);
    let ds = [LopXuong::Chinh, LopXuong::Sua, LopXuong::Xoan, LopXuong::Mem];
    let (mut xs, mut cha, mut lop) = (Vec::new(), Vec::new(), Vec::new());
    for j in 0..n {
        let c = if j == 0 || r.duoi(8) == 0 { None } else { Some(r.duoi(j)) };
        let l = ds[r.duoi(4)];
        let m = cung_ngau(r.u(), 2.0).as_mat4();
        xs.push(Xuong { ten: format!("x{j}"), cha: c, nghi: m, dai: 0.3 + r.f() as f32, lop: l });
        cha.push(c);
        lop.push(l);
    }
    (BoKhung::moi(xs, vec![]).unwrap(), cha, lop)
}

#[test]
fn ho_trung_dinh_nghia_python_tren_cay_ngau_nhien() {
    let mut tong = 0;
    for hat in 1..=40u64 {
        let (k, cha, lop) = khung_ngau(hat, 5 + (hat as usize * 7) % 40);
        for i in 0..cha.len() {
            assert_eq!(ho(&k, i), ho_py(&cha, &lop, i), "cây {hat} xương {i}");
            tong += 1;
        }
        assert!(ho(&k, cha.len() + 3).iter().all(|&b| !b)); // chỉ số ngoài khung: rỗng, không panic
    }
    println!("họ: {tong} xương trên 40 cây ngẫu nhiên trùng định nghĩa Python");
}

#[test]
fn tam_doan_va_doc_truc_trung_vet_can_tu_viet() {
    let mut r = Ngau(777);
    let mut so_tam = 0;
    for hat in 1..=12u64 {
        let (k, _, _) = khung_ngau(hat + 100, 12);
        let n = 600;
        let dinh: Vec<Vec3> = (0..n).map(|_| (DVec3::new(r.f(), r.f(), r.f()) * 2.0 - 1.0).as_vec3()).collect();
        let tam: Vec<[u32; 3]> = (0..800).map(|_| [r.duoi(n) as u32, r.duoi(n) as u32, r.duoi(n) as u32]).collect();
        let (mut cp, mut xs, mut ws) = (vec![0u32], Vec::new(), Vec::new());
        for _ in 0..n {
            let m = 1 + r.duoi(3);
            let mut w: Vec<f32> = (0..m).map(|_| r.f() as f32 + 0.05).collect();
            let s: f32 = w.iter().sum();
            w.iter_mut().for_each(|x| *x /= s);
            for x in w {
                xs.push(r.duoi(12) as u32);
                ws.push(x);
            }
            cp.push(xs.len() as u32);
        }
        let da = Da { con_tro: cp.clone(), xuong: xs.clone(), trong_so: ws.clone() };
        let nv = NhanVat { dinh: dinh.clone(), tam: tam.clone(), khung: k.clone(), da: Some(da), ..Default::default() };
        for i in [0usize, 3, 5, 11] {
            for (tu, den) in [(0.0f32, 1.0f32), (-0.4, 0.4), (0.25, 0.75), (-3.0, 3.0), (0.5, 0.2)] {
                let (ho, x) = (ho_py(&nv.khung.xuong.iter().map(|x| x.cha).collect::<Vec<_>>(), &nv.khung.xuong.iter().map(|x| x.lop).collect::<Vec<_>>(), i), &nv.khung.xuong[i]);
                let (dau, truc, dai) = (x.nghi.col(3).truncate().as_dvec3(), x.nghi.col(1).truncate().as_dvec3(), x.dai as f64);
                let (tu64, den64): (f64, f64) = (tu.to_string().parse().unwrap(), den.to_string().parse().unwrap());
                let trong: Vec<bool> = (0..n)
                    .map(|v| {
                        let t = (dinh[v].as_dvec3() - dau).dot(truc) / dai;
                        let tong: f64 = (cp[v] as usize..cp[v + 1] as usize).filter(|&q| ho[xs[q] as usize]).map(|q| ws[q] as f64).sum();
                        t >= tu64 && t <= den64 && tong >= 0.5
                    })
                    .collect();
                let mong: Vec<u32> = (0..tam.len() as u32).filter(|&q| tam[q as usize].iter().all(|&v| trong[v as usize])).collect();
                assert_eq!(tam_doan(&nv, i, tu, den), mong, "cây {hat} xương {i} [{tu},{den}]");
                let dv: Vec<u32> = (0..n as u32).filter(|&v| trong[v as usize]).collect();
                assert_eq!(dinh_doan(&nv, i, tu, den), dv);
                so_tam += mong.len();
            }
            let t = doc_truc(&nv, i, &nv.dinh);
            let x = &nv.khung.xuong[i];
            for v in 0..n {
                let m = (nv.dinh[v].as_dvec3() - x.nghi.col(3).truncate().as_dvec3()).dot(x.nghi.col(1).truncate().as_dvec3()) / x.dai as f64;
                assert!((t[v] as f64 - m).abs() <= 1e-5 * m.abs().max(1.0));
            }
        }
    }
    println!("tam_doan: trùng vét cạn tự viết, tổng {so_tam} tam giác chọn");
    assert!(so_tam > 0);
}

#[test]
fn bien_bao_gom_va_khung_thieu() {
    // xương dọc trục y, dai = 1, một đỉnh đúng t = 0,5 (biên) và đỉnh t = 0.5000001 (ngoài)
    let k = BoKhung::moi(vec![Xuong { ten: "a".into(), cha: None, nghi: Mat4::IDENTITY, dai: 1.0, lop: LopXuong::Chinh }], vec![]).unwrap();
    let dinh = vec![Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.5, 0.0), Vec3::new(0.0, 0.5, 1.0), Vec3::new(0.0, 0.6, 0.0)];
    let da = Da { con_tro: vec![0, 1, 2, 3, 4], xuong: vec![0; 4], trong_so: vec![1.0; 4] };
    let nv = NhanVat { dinh, tam: vec![[0, 1, 2], [0, 1, 3]], khung: k, da: Some(da), ..Default::default() };
    assert_eq!(tam_doan(&nv, 0, 0.0, 0.5), vec![0]); // t = 0,5 đúng nằm trong (bao gồm biên), tam giác 1 có đỉnh t = 0,6
    assert!(tam_doan(&nv, 0, 0.0, 0.49).is_empty());
    assert!(tam_doan(&nv, 7, 0.0, 1.0).is_empty()); // xương không có
    let nv2 = NhanVat { da: None, ..nv.clone() };
    assert!(tam_doan(&nv2, 0, 0.0, 1.0).is_empty()); // không da → không họ
}

#[test]
fn vang_tat_tam_giac_doan() {
    let (mut so_vung, mut sai) = (0, Vec::new());
    let mut lech_bat = 0;
    for ca in CA {
        let v = mo(&format!("do_{ca}"));
        for b in ["tat", "bat"] {
            let nv = nhan_vat(&v, b);
            for g in ten_theo(&v, "vao.vung.", &format!(".{b}.xuong")) {
                let k = |s: &str| format!("vao.vung.{g}.{b}.{s}");
                let (xuong, tu, den) = (so(&v, &k("xuong")) as usize, so(&v, &k("tu")) as f32, so(&v, &k("den")) as f32);
                let ra = tam_doan(&nv, xuong, tu, den);
                let vang = u32s(&v, &k("tam"));
                if b == "tat" {
                    so_vung += 1;
                    if ra != vang {
                        sai.push(format!("{ca}/{g}: {} vs vàng {}", ra.len(), vang.len()));
                    }
                } else if ra != vang {
                    lech_bat += 1; // ô BẬT là TẠM: chỉ đếm
                }
            }
        }
    }
    println!("DA-3.2 vàng biến thể TẮT: {so_vung} vùng, {} lệch; (BẬT, tạm: {lech_bat} lệch)", sai.len());
    assert!(so_vung >= 30 && sai.is_empty(), "{sai:?}");
}
