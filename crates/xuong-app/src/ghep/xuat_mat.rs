//! Xuất kèm màu các bộ phận (da, môi, mắt, miệng, móng) và lông mi, lông mày, lông mu (khi bật).
//!
//! `chia`: nhân vật → cùng đỉnh thân (chỉ số 0..N giữ nguyên), tam giác xếp lại thành một nhóm (primitive) mỗi bộ
//! phận hiện, sợi và lớp nền (`BoSoi::luoi_dai`) nối sau thân (theo xương và nút gạt của da nó bám). Màu đi theo nhân vật dạng
//! `ghi_chu["ngoai_hinh"]` → mọi đường xuất dựng lại vật liệu bằng `vat_lieu`, không phải truyền thêm tham số.
use crate::ghep::mat_mi::{BoPhan, PhanMat, BO_PHAN};
use crate::ghep::mat_mi_soi::BoSoi;
use crate::ngoai_hinh::{self, NgoaiHinh, NgoaiHinhTep};
use xuong_vai::do_may::tam_da;
use xuong_kieu::kieu::{phap_tuyen, Anh, AnhRgba8, Da, LoaiBe, MoTaVatLieu, NhanVat, NhomLuoi, Vec2, Vec3};
use xuong_ve::kieu::{VatLieu, VlMat};
use xuong_xuat::kieu::LuoiPhu;

const KHOA: &str = "ngoai_hinh";
/// Cạnh ảnh mắt; bề rộng ảnh dải màu (dải nằm giữa ảnh: uv.x 0..1 → 0,25..0,75, mép lặp của ảnh không lẫn màu).
const CANH_MAT: u32 = 256;
const DAI_RONG: u32 = 64;

/// Nhân vật chia theo bộ phận; nguồn khác (không khớp `p`) → lỗi.
pub fn chia(nv: &NhanVat, p: &PhanMat, n: &NgoaiHinh) -> Result<NhanVat, String> {
    if p.uv.len() != nv.dinh.len() || nv.da.is_none() {
        return Err("nhân vật không khớp dữ liệu chia bộ phận".into());
    }
    let mut ra = NhanVat { tam: Vec::with_capacity(nv.tam.len()), nhom: Vec::new(), ..nv.clone() };
    let mut uv = p.uv.clone();
    p.tam.iter().zip(BO_PHAN).filter(|(_, b)| *b != BoPhan::Mat).flat_map(|(t, _)| t.iter().flatten()).for_each(|&i| uv[i as usize].x = p.uv[i as usize].x * 0.5 + 0.25);
    ra.uv = Some(uv);
    let vat_lieu = vat_lieu(n).0;
    let (mut soi, mut phap, mut phap_soi) = (Vec::new(), Vec::new(), Vec::new());
    phap_tuyen(&nv.dinh, &nv.tam, &mut phap);
    for (b, vl) in BO_PHAN.iter().filter(|b| ngoai_hinh::vat_lieu(**b, n).is_some()).zip(&vat_lieu) {
        let bo = match b {
            BoPhan::LongMi => &p.long_mi,
            BoPhan::LongMay => &p.long_may,
            BoPhan::LongMu => &p.long_mu,
            _ => {
                let dau = ra.tam.len() as u32;
                ra.tam.extend_from_slice(&p.tam[*b as usize]);
                ra.nhom.push(NhomLuoi { tam: dau..ra.tam.len() as u32, vat_lieu: ra.nhom.len() as u32, loai: vl.loai });
                continue;
            }
        };
        let (mut bo, tam) = bo.dai(&nv.dinh, &phap);
        let l = bo.luoi_dai(&tam, &nv.dinh, &phap);
        bo.gop_nen();
        // uv.y = phần pha về da → chỗ trên ảnh dải màu; lông mu không pha.
        let uv = l.uv.filter(|u| !u.is_empty()).map(|u| u.iter().map(|t| Vec2::new(t.y * 0.5 + 0.25, 0.5)).collect());
        phap_soi.extend(l.phap);
        soi.push((LuoiPhu { ten: vl.ten.clone(), dinh: l.vi_tri, tam: l.tam, uv, da: da_theo(&bo, nv), vat_lieu: vl.clone() }, bo));
    }
    let than = vat_lieu[..ra.nhom.len()].to_vec();
    let (phu, bo): (Vec<_>, Vec<_>) = soi.into_iter().unzip();
    let mut ra = xuong_xuat::phu::gop_phu(&ra, &than, &phu).map_err(|e| e.to_string())?.0;
    // Sợi và nền sáng theo da bên dưới như trong app (sợi mi hai mặt chung đỉnh: pháp tuyến tự tính triệt tiêu).
    let mut phap = ra.phap.take().unwrap_or_else(|| xuong_xuat::phap_tuyen::tinh(&ra.dinh, &ra.tam));
    phap.splice(nv.dinh.len().., phap_soi);
    ra.phap = Some(phap);
    let mut dau = nv.dinh.len() as u32;
    for (b, l) in bo.iter().zip(&phu) {
        them_hinh(&mut ra, nv, b, &l.dinh, dau);
        dau += l.dinh.len() as u32;
    }
    let chu = NgoaiHinhTep::serialize(n, serde_json::value::Serializer).map_err(|e| e.to_string())?;
    ra.ghi_chu.insert(KHOA.into(), chu.to_string());
    Ok(ra)
}

/// Bỏ da và móng nằm dưới đồ (`da_an` theo đỉnh thân) khỏi nhân vật đã `chia` và đã gộp áo. Chỉ bỏ tam giác: chỉ số đỉnh,
/// pháp tuyến (tính trên cả thân) và nút gạt giữ nguyên.
pub fn an_da(nv: &mut NhanVat, da_an: &[bool]) {
    let mut tam = Vec::with_capacity(nv.tam.len());
    for g in &mut nv.nhom {
        let dau = tam.len() as u32;
        tam.extend(tam_da(&nv.tam[g.tam.start as usize..g.tam.end as usize], da_an));
        g.tam = dau..tam.len() as u32;
    }
    nv.tam = tam;
}

/// Da của điểm bám = hàng da của đỉnh thân gần nó nhất trong tam giác bám (không tăng số xương mỗi đỉnh).
fn da_theo(bo: &BoSoi, nv: &NhanVat) -> Da {
    let mut ra = Da { con_tro: vec![0], ..Da::default() };
    for d in &bo.diem {
        let k = (0..3).max_by(|a, b| d.w[*a].total_cmp(&d.w[*b])).unwrap_or(0);
        let (x, w) = nv.da.as_ref().map_or((&[][..], &[][..]), |da| da.hang(d.tam[k] as usize));
        ra.xuong.extend_from_slice(x);
        ra.trong_so.extend_from_slice(w);
        ra.con_tro.push(ra.xuong.len() as u32);
    }
    ra
}

/// Thêm độ dời của sợi `bo` (đỉnh bắt đầu ở `dau`, vị trí nghỉ `nghi`) vào từng nút gạt: sợi dựng lại trên da đã gạt.
fn them_hinh(ra: &mut NhanVat, nv: &NhanVat, bo: &BoSoi, nghi: &[Vec3], dau: u32) {
    let mut dung = vec![false; nv.dinh.len()];
    bo.diem.iter().flat_map(|d| d.tam).for_each(|i| dung[i as usize] = true);
    // Pháp tuyến chỉ cần đúng ở đỉnh bám: đủ các tam giác chạm đỉnh đó.
    let gan: Vec<[u32; 3]> = nv.tam.iter().filter(|t| t.iter().any(|&i| dung[i as usize])).copied().collect();
    gan.iter().flatten().for_each(|&i| dung[i as usize] = true);
    let mut phap = Vec::new();
    for (h, goc) in ra.hinh.iter_mut().zip(&nv.hinh) {
        if !goc.chi_so.iter().any(|&i| dung[i as usize]) {
            continue;
        }
        let mut dinh = nv.dinh.clone();
        goc.chi_so.iter().zip(&goc.delta).for_each(|(&i, d)| dinh[i as usize] += *d);
        phap_tuyen(&dinh, &gan, &mut phap);
        for (i, (p, q)) in bo.vi_tri(&dinh, &phap).iter().zip(nghi).enumerate() {
            if p.distance_squared(*q) > 1e-14 {
                h.chi_so.push(dau + i as u32);
                h.delta.push(*p - *q);
            }
        }
    }
}

/// Màu đi kèm nhân vật đã `chia`; None = nhân vật thường.
pub fn ngoai_hinh_cua(nv: &NhanVat) -> Option<NgoaiHinh> {
    NgoaiHinhTep::deserialize(&mut serde_json::Deserializer::from_str(nv.ghi_chu.get(KHOA)?)).ok()
}

/// Vật liệu + ảnh của các bộ phận đang hiện, đúng thứ tự nhóm của `chia`.
pub fn vat_lieu(n: &NgoaiHinh) -> (Vec<MoTaVatLieu>, Vec<Anh>) {
    let (mut ra, mut anh) = (Vec::new(), Vec::new());
    for b in BO_PHAN {
        let Some(vl) = ngoai_hinh::vat_lieu(b, n) else { continue };
        let (ten, loai) = match b {
            BoPhan::Da => ("da", LoaiBe::Da),
            BoPhan::Mat => ("mat", LoaiBe::Mat),
            BoPhan::Rang => ("rang", LoaiBe::Rang),
            BoPhan::Loi => ("loi", LoaiBe::Loi),
            BoPhan::Luoi => ("luoi", LoaiBe::Luoi),
            BoPhan::Mong => ("mong", LoaiBe::Khac),
            BoPhan::LongMi => ("long_mi", LoaiBe::Khac),
            BoPhan::LongMay => ("long_may", LoaiBe::Khac),
            BoPhan::LongMu => ("long_mu", LoaiBe::Khac),
        };
        let mut m = MoTaVatLieu { ten: ten.into(), loai, mau_goc: [1.0; 4], ..Default::default() };
        let tron = |a: [f32; 3], b: [f32; 3], t: f32| std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t);
        match vl {
            VatLieu::Da(v) => {
                m.nham = v.nham;
                // Mi, mày pha về da ở vùng 3 (vùng 3 của da là quầng ngực, chưa xuất).
                let hai = if matches!(b, BoPhan::LongMi | BoPhan::LongMay) { v.vung_3 } else { v.vung_2 };
                match hai.filter(|x| x.0 != v.mau_goc) {
                    Some((hai, _)) => {
                        m.anh_mau = Some(anh.len() as u32);
                        anh.push(ve_anh(DAI_RONG, 4, |uv| tron(v.mau_goc, hai, ((uv.x - 0.25) * 2.0).clamp(0.0, 1.0))));
                    }
                    None => m.mau_goc = [v.mau_goc[0], v.mau_goc[1], v.mau_goc[2], 1.0],
                }
            }
            VatLieu::Mat(v) => {
                (m.nham, m.anh_mau) = (0.08, Some(anh.len() as u32));
                anh.push(ve_anh(CANH_MAT, CANH_MAT, |uv| mau_mat(uv, &v)));
            }
            VatLieu::Toc(v) => (m.mau_goc, m.nham, m.hai_mat) = ([v.mau[0], v.mau[1], v.mau[2], 1.0], 0.6, true),
            VatLieu::Don([r, g, b]) => (m.mau_goc, m.nham, m.hai_mat) = ([r, g, b, 1.0], 0.9, true),
            _ => {}
        }
        ra.push(m);
    }
    (ra, anh)
}

/// Ảnh sRGB từ hàm màu tuyến tính theo uv.
fn ve_anh(rong: u32, cao: u32, mau: impl Fn(Vec2) -> [f32; 3]) -> Anh {
    let byte = |x: f32| (xuong_ve::tong_mau::ma_hoa_srgb(x.clamp(0.0, 1.0)) * 255.0 + 0.5) as u8;
    let diem = |i: u32| mau(Vec2::new(((i % rong) as f32 + 0.5) / rong as f32, ((i / rong) as f32 + 0.5) / cao as f32));
    let dl = (0..rong * cao).flat_map(|i| { let c = diem(i).map(byte); [c[0], c[1], c[2], 255] }).collect();
    Anh::Tho(AnhRgba8 { rong, cao, dl, srgb: true })
}

/// `mat_mau` của `mat.wgsl` (vân, vành, viền mống, con ngươi, lòng trắng) viết lại bằng Rust, rồi pha về màu nền.
fn mau_mat(uv: Vec2, v: &VlMat) -> [f32; 3] {
    let (d, mong) = (uv - 0.5, v.mau_mong.unwrap_or([0.25, 0.17, 0.08]));
    let muot = |a: f32, b: f32, x: f32| { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    let bam = |x: f32| ((x * 127.1 + 11.7).sin() * 43758.547).rem_euclid(1.0);
    let (r, vong) = (d.length(), d.y.atan2(d.x) / std::f32::consts::TAU + 0.5);
    let nhieu = |o: f32, hat: f32| {
        let (i, f) = ((vong * o).floor(), (vong * o).fract());
        let (a, b) = (bam(i + hat), bam((i + 1.0) % o + hat));
        a + (b - a) * f * f * (3.0 - 2.0 * f)
    };
    let k = ((r - 0.08) / 0.12).clamp(0.0, 1.0);
    let soi = 0.55 * nhieu(90.0, 0.0) + 0.3 * nhieu(41.0, 200.0 + (k * 3.0).floor()) + 0.15 * nhieu(13.0, 400.0);
    let sang = (0.5 + soi) * (1.0 + 0.45 * (-((k - 0.22) / 0.16).powi(2)).exp()) * (1.0 - 0.78 * muot(0.68, 1.0, k));
    let (khoe, ngoai, nguoi) = (muot(0.26, 0.48, r) * 0.6, muot(0.186, 0.212, r), muot(0.074, 0.088, r));
    std::array::from_fn(|c| {
        let trang = [0.74, 0.71, 0.68][c] + ([0.66, 0.46, 0.41][c] - [0.74, 0.71, 0.68][c]) * khoe;
        let m = mong[c] * sang;
        let x = 0.004 + (m + (trang - m) * ngoai - 0.004) * nguoi;
        v.hoa.0[c] + (x - v.hoa.0[c]) * v.hoa.1
    })
}
