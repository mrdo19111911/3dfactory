//! G-9: đặt tóc danh mục có đầu mẫu = CHỒNG THEO MẮT + CHIẾU XUYÊN TÂM (`xuong_toc::can_dau_mau::{doi_theo_mat,
//! bang_dau_mau, dat_xuyen_tam}`). Phần của app: mắt đầu mẫu đọc từ tệp `<đầu mẫu>.moc.toml` (`mat = [x, y, z]`, hệ toạ
//! độ của chính tệp đầu mẫu; đọc một lần theo đường), độ cao mắt nhân vật = trung bình y các đỉnh cầu mắt
//! (`KhoToc::dat_dinh_mat`) trên đúng nhân vật đang dựng, và NHỚ một bảng xuyên tâm theo (dấu vân hình nhân vật, đường
//! đầu mẫu, bit của Δy) để cùng nhân vật đổi kiểu tóc không dựng lại bảng. G-11: khớp tai (`KhopTai`) dựng cùng lúc và
//! nhớ chung với bảng (cùng khoá); z mắt = trung bình z các đỉnh cầu mắt; nhân vật không có đỉnh mắt ⇒ không khớp tai.
use serde::Deserialize;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use xuong_kieu::kieu::{Mat4, NhanVat, Vec3};
use xuong_toc::can_dau_mau::{bang_dau_mau, dat_xuyen_tam, doi_theo_mat, ma_tran_dau_mau, tam_xuyen_tam};
use xuong_toc::khop_tai::{dung_khop_tai, KhopTai, KHOP_TAI};
use xuong_toc::do_can::DoCan;
use xuong_toc::kieu::LuoiToc;
use xuong_toc::nguon_toc::ap_ma_tran;
use xuong_toc::xuyen_tam::{BangXuyenTam, ThamSoXt};
use xuong_va_cham::kc_hop::KcHop;

/// Nội dung `.moc.toml` (khoá khác bỏ qua).
#[derive(Deserialize)]
struct Moc {
    mat: [f32; 3],
}

/// Tệp mốc cạnh tệp đầu mẫu `dau_mau`: cùng tên, đuôi `.moc.toml` (`dau.glb` → `dau.moc.toml`).
pub fn duong_moc(dau_mau: &Path) -> PathBuf {
    dau_mau.with_extension("moc.toml")
}

/// Đọc tâm giữa hai mắt của đầu mẫu từ tệp mốc `p`. Thiếu / hỏng / không hữu hạn ⇒ lỗi một dòng.
pub fn doc_moc(p: &Path) -> Result<Vec3, String> {
    let s = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let m: Moc = xuong_goi::doc_toml(&s).map_err(|e| format!("{}: {e}", p.display()))?;
    let v = Vec3::from_array(m.mat);
    if !v.is_finite() {
        return Err(format!("{}: `mat` không hữu hạn", p.display()));
    }
    Ok(v)
}

/// Trung bình y các đỉnh `chi_so` của `nv` (thứ tự cộng như bản thử `om_dau/do_f.rs`). Rỗng / chỉ số ngoài phạm vi ⇒ None.
pub fn y_mat(nv: &NhanVat, chi_so: &[u32]) -> Option<f32> {
    if chi_so.is_empty() || chi_so.iter().any(|&i| i as usize >= nv.dinh.len()) {
        return None;
    }
    let y: Vec<f32> = chi_so.iter().map(|&i| nv.dinh[i as usize].y).collect();
    Some(y.iter().sum::<f32>() / y.len() as f32)
}

/// Như `y_mat` nhưng theo z (độ sâu mắt cho khớp tai G-11).
pub fn z_mat(nv: &NhanVat, chi_so: &[u32]) -> Option<f32> {
    if chi_so.is_empty() || chi_so.iter().any(|&i| i as usize >= nv.dinh.len()) {
        return None;
    }
    Some(chi_so.iter().map(|&i| nv.dinh[i as usize].z).sum::<f32>() / chi_so.len() as f32)
}

/// Dựng khớp tai G-11 cho bảng `b` (đầu mẫu `dau` sau `m` + `dy`, da `nv`) và ghi nhật ký. Không có mắt ⇒ None.
fn khop_tai(dau: &LuoiToc, m: Mat4, dy: f32, hop: (Vec3, Vec3), nv: &NhanVat, z_mat: Option<f32>, b: &BangXuyenTam) -> Option<KhopTai> {
    if !KHOP_TAI {
        return None;
    }
    let Some(mz) = z_mat else {
        xuong_nhat_ky::buoc!("toc", "khớp tai: bỏ qua (nguồn không có đỉnh mắt)");
        return None;
    };
    let mut a = ap_ma_tran(dau, m);
    a.dinh.iter_mut().for_each(|p| p.y += dy);
    let k = dung_khop_tai((&a.dinh, &a.tam), (&nv.dinh, &nv.tam), tam_xuyen_tam(hop), mz, Some(b));
    let mut s = String::new();
    for (i, ben) in ["+x", "-x"].iter().enumerate() {
        let wh = |t: &xuong_toc::tim_tai::TaiMotBen| format!("{:.0}×{:.0}", (t.hop[3] - t.hop[2]) * 1e3 + 1.0, (t.hop[1] - t.hop[0]) * 1e3 + 1.0);
        let (ta, tb) = (&k.tai[0][i], &k.tai[1][i]);
        let ghi = if k.co(i) { "" } else { " KHÔNG khớp (tai < 300 mm²), E = đồng nhất" };
        s += &format!("{ben}: {} / {} mm ({} / {} mm²){ghi}; ", wh(ta), wh(tb), ta.dien_tich, tb.dien_tich);
    }
    let [s0, s1] = k.s;
    xuong_nhat_ky::buoc!("toc", "khớp tai: tai mẫu / tai nhân vật W×H mm mỗi bên {s}S = ({:.3}, {:.3}) / ({:.3}, {:.3}), {:.0} ms", s0.0, s0.1, s1.0, s1.1, k.ms_dung);
    Some(k)
}

/// Dấu vân hình nhân vật: băm bit của mọi đỉnh + số tam giác.
pub fn van_hinh(nv: &NhanVat) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    nv.dinh.iter().for_each(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()].hash(&mut h));
    nv.tam.len().hash(&mut h);
    h.finish()
}

/// Khoá bảng: (dấu vân hình, đường đầu mẫu, bit của Δy, 16 bit của `m`: `m` và hộp đầu suy từ trọng số da + khung,
/// dấu vân hình không băm chúng).
type Khoa = (u64, String, u32, [u32; 16]);

/// Trạng thái G-9 của kho tóc thật.
#[derive(Default)]
pub struct DatXuyenTam {
    chi_so_mat: Option<Arc<[u32]>>,
    /// Mắt đầu mẫu theo đường đầu mẫu (None = thiếu / hỏng, đã ghi nhật ký một lần).
    mat_mau: HashMap<String, Option<Vec3>>,
    bang: Option<(Khoa, Arc<BangXuyenTam>)>,
    /// Số lần đã dựng bảng (để kiểm "không dựng lại").
    pub so_lan_dung_bang: usize,
    /// Δy (m) của lần đặt gần nhất.
    pub dy_gan_nhat: Option<f32>,
}

impl DatXuyenTam {
    pub fn dat_dinh_mat(&mut self, chi_so: Arc<[u32]>) {
        self.chi_so_mat = Some(chi_so);
    }

    /// Mắt của đầu mẫu ở đường `p` (tương đối từ `goc`), đọc lần đầu rồi nhớ.
    fn mat_mau(&mut self, goc: &Path, p: &str) -> Option<Vec3> {
        *self.mat_mau.entry(p.into()).or_insert_with(|| {
            doc_moc(&duong_moc(&goc.join(p))).map_err(|e| xuong_nhat_ky::buoc!("toc", "mốc mắt đầu mẫu: {e}")).ok()
        })
    }

    /// Đặt tóc thô `tho` (kiểu `id`) theo đầu mẫu `dau` (đường `p`) lên `nv`: (lưới, ma trận đầu mẫu, đo đẩy, mô tả đường).
    #[allow(clippy::too_many_arguments)]
    pub fn dat(&mut self, goc: &Path, id: &str, p: &str, dau: &LuoiToc, tho: &LuoiToc, hop: (Vec3, Vec3), kc: &KcHop, nv: &NhanVat) -> (LuoiToc, Mat4, DoCan, String) {
        let t0 = Instant::now();
        let (m, _) = ma_tran_dau_mau(dau, hop, kc);
        let ms_m = t0.elapsed().as_secs_f64() * 1e3;
        let mat_a = self.mat_mau(goc, p);
        let y_b = self.chi_so_mat.as_deref().and_then(|c| y_mat(nv, c));
        let dy = match (mat_a, y_b) {
            (Some(a), Some(b)) => {
                let dy = doi_theo_mat(m, a, b);
                xuong_nhat_ky::buoc!("toc", "chồng theo mắt: Δy {:+.2} mm (mắt mẫu {:.4} m, mắt nhân vật {b:.4} m)", dy * 1e3, m.transform_point3(a).y);
                dy
            }
            (None, _) => {
                xuong_nhat_ky::buoc!("toc", "chồng theo mắt: Δy = 0 (thiếu mốc mắt đầu mẫu {p})");
                0.0
            }
            (Some(_), None) => {
                let ly_do = if self.chi_so_mat.is_some() { "đỉnh mắt nhân vật rỗng / ngoài phạm vi" } else { "nguồn không có đỉnh mắt" };
                xuong_nhat_ky::buoc!("toc", "chồng theo mắt: Δy = 0 ({ly_do})");
                0.0
            }
        };
        self.dy_gan_nhat = Some(dy);
        let khoa: Khoa = (van_hinh(nv), p.to_string(), dy.to_bits(), m.to_cols_array().map(f32::to_bits));
        let bang = match &self.bang {
            Some((k, b)) if *k == khoa => {
                xuong_nhat_ky::buoc!("toc", "bảng xuyên tâm: dùng lại");
                b.clone()
            }
            _ => {
                let t1 = Instant::now();
                let mut b = bang_dau_mau(dau, m, dy, hop, kc, &ThamSoXt::default());
                xuong_nhat_ky::buoc!("toc", "bảng xuyên tâm: dựng {:.0} ms, nút hợp lệ {}/{}", t1.elapsed().as_secs_f64() * 1e3, b.hop_le.0, b.hop_le.1);
                b.tai = khop_tai(dau, m, dy, hop, nv, self.chi_so_mat.as_deref().and_then(|c| z_mat(nv, c)), &b);
                let b = Arc::new(b);
                self.so_lan_dung_bang += 1;
                self.bang = Some((khoa, b.clone()));
                b
            }
        };
        let t2 = Instant::now();
        let (t, so, xt) = dat_xuyen_tam(tho, m, dy, &bang, kc, 1e-3);
        if bang.tai.is_some() {
            xuong_nhat_ky::buoc!("toc", "khớp tai \"{id}\": dời {} đỉnh, lớn nhất {:.2} mm, {:.1} ms", xt.tai.so_dinh_doi, xt.tai.doi_max * 1e3, xt.tai.ms);
        }
        xuong_nhat_ky::buoc!("toc", "chiếu xuyên tâm \"{id}\": {} đỉnh, trung vị {:.2} mm, lớn nhất {:.2} mm", xt.so_dinh, xt.trung_vi * 1e3, xt.lon_nhat * 1e3);
        xuong_nhat_ky::buoc!("toc", "nâng mảnh to \"{id}\": xét {} tam giác, thiếu khe {} (sâu nhất {:.2} mm), để nguyên {} mảnh xuyên, nâng {} đỉnh (cao nhất {:.2} mm), bị trần chặn {}, lớp trên chặn {} đỉnh / {} mảnh, còn thiếu {:.2} mm, {:.1} ms (cả bước chiếu + đẩy + nâng)", xt.mat.so_tam_xet, xt.mat.so_tam_thieu, xt.mat.thieu_dau * 1e3, xt.mat.so_tam_bo, xt.mat.so_dinh_nang, xt.mat.nang_max * 1e3, xt.mat.so_tam_vuot, xt.mat.so_dinh_lop_chan, xt.mat.so_tam_lop_chan, xt.mat.thieu_con * 1e3, t2.elapsed().as_secs_f64() * 1e3);
        (t, m, so, format!("đầu mẫu + xuyên tâm (ma trận {ms_m:.0} ms)"))
    }
}
