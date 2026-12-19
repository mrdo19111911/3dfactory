//! XUAT-3.2 — `VRMC_vrm.humanoid` từ `BoKhung::ten_vrm` (chuyển từ `bo_xuong/_glb_vrm.vrm_mo_rong`).

use crate::kieu::{BoKhung, LoiXuat, TenVrm, Value};
use serde_json::{json, Map};

/// Dựng object `humanoid` = `{"humanBones": {"<tên VRM>": {"node": <chỉ số xương>}, …}}` (chỉ số nút = chỉ số
/// xương). Trả kèm danh sách tên VRM bị bỏ qua (Python: tên VRM lạ; Rust: `TenVrm` đã chặn tên lạ nên thường rỗng).
///
/// Lỗi: thiếu một trong 15 xương bắt buộc (`TenVrm::BAT_BUOC`) → `LoiXuat::ThieuXuongVrm` nêu ĐỦ tên thiếu theo
/// thứ tự bảng; hai TenVrm trỏ cùng một xương hoặc trỏ ngoài khung → `LoiXuat::DauVaoSai`.
///
/// Phần tử thứ hai: vì Rust không có tên VRM lạ, ở đây chứa CẢNH BÁO phân cấp (`canh_bao_phan_cap`) — xương VRM
/// mà tổ tiên VRM gần nhất có mặt không phải tổ tiên của nó trong khung. Không chặn ghi.
///
/// **XUAT-3.2 — pass:** dict trùng `_glb_vrm.vrm_mo_rong(...)["humanoid"]` golden; thiếu bắt buộc → Err nêu đủ tên.
pub fn humanoid(khung: &BoKhung) -> Result<(Value, Vec<String>), LoiXuat> {
    let thieu = thieu_bat_buoc(khung);
    if !thieu.is_empty() {
        return Err(LoiXuat::ThieuXuongVrm(thieu.iter().map(|t| t.ten().to_string()).collect()));
    }
    let bang = bang_gan(khung)?;
    let mut xuong = Map::with_capacity(khung.ten_vrm.len());
    for &(t, i) in &khung.ten_vrm {
        xuong.insert(t.ten().to_string(), json!({ "node": i }));
    }
    let canh_bao = canh_bao_tu_bang(khung, &bang);
    Ok((json!({ "humanBones": Value::Object(xuong) }), canh_bao))
}

/// Tên các xương bắt buộc mà khung chưa gán (thứ tự `TenVrm::BAT_BUOC`). Rỗng = đủ.
///
/// **XUAT-3.2** (hàm phụ của `humanoid`).
pub fn thieu_bat_buoc(khung: &BoKhung) -> Vec<TenVrm> {
    TenVrm::BAT_BUOC.iter().copied().filter(|t| !khung.ten_vrm.iter().any(|(v, _)| v == t)).collect()
}

/// Cảnh báo phân cấp (THÊM, XUAT-3.2): với mỗi xương VRM đã gán (trừ hips), tổ tiên VRM gần nhất có mặt theo
/// `TenVrm::cha_chuan` phải là tổ tiên của nó trong cây `BoKhung`. Đầu vào sai (trùng/ngoài khung) → Err.
pub fn canh_bao_phan_cap(khung: &BoKhung) -> Result<Vec<String>, LoiXuat> {
    let bang = bang_gan(khung)?;
    Ok(canh_bao_tu_bang(khung, &bang))
}

/// Bảng TenVrm → chỉ số xương; kiểm trùng TenVrm, trùng xương, ngoài khung.
fn bang_gan(khung: &BoKhung) -> Result<[Option<usize>; 55], LoiXuat> {
    let n = khung.so_xuong();
    let mut bang = [None; 55];
    let mut chu: Vec<Option<TenVrm>> = vec![None; n];
    for &(t, i) in &khung.ten_vrm {
        if i >= n {
            return Err(LoiXuat::DauVaoSai(format!("ten_vrm {} trỏ xương {i} ngoài khung ({n} xương)", t.ten())));
        }
        if bang[t.chi_so()].is_some() {
            return Err(LoiXuat::DauVaoSai(format!("tên VRM {} được gán hai lần", t.ten())));
        }
        if let Some(cu) = chu[i] {
            let ten = &khung.xuong[i].ten;
            return Err(LoiXuat::DauVaoSai(format!("xương '{ten}' bị gán cho hai tên VRM: {} và {}", cu.ten(), t.ten())));
        }
        bang[t.chi_so()] = Some(i);
        chu[i] = Some(t);
    }
    Ok(bang)
}

fn canh_bao_tu_bang(khung: &BoKhung, bang: &[Option<usize>; 55]) -> Vec<String> {
    let mut ra = Vec::new();
    for &(t, i) in &khung.ten_vrm {
        let mut tren = t.cha_chuan();
        while let Some(c) = tren {
            if bang[c.chi_so()].is_some() {
                break;
            }
            tren = c.cha_chuan();
        }
        let Some((c, j)) = tren.and_then(|c| bang[c.chi_so()].map(|j| (c, j))) else { continue };
        if !la_to_tien(khung, j, i) {
            ra.push(format!(
                "humanoid: {} (xương '{}') không nằm dưới {} (xương '{}') trong cây khung",
                t.ten(), khung.xuong[i].ten, c.ten(), khung.xuong[j].ten
            ));
        }
    }
    ra
}

/// `j` có phải tổ tiên thật sự của `i` (đi theo `cha`, chặn vòng/ngoài khung bằng số bước) không.
fn la_to_tien(khung: &BoKhung, j: usize, i: usize) -> bool {
    let mut k = khung.xuong.get(i).and_then(|x| x.cha);
    for _ in 0..khung.so_xuong() {
        match k {
            Some(c) if c == j => return true,
            Some(c) => k = khung.xuong.get(c).and_then(|x| x.cha),
            None => return false,
        }
    }
    false
}
