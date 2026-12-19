//! Byte tay cho mẫu VRM giả: chunk BIN (1 tam giác có da 2 xương + 1 morph target) và hàm đóng gói GLB.
//! Viết tay theo glTF 2.0, KHÔNG dùng bộ ghi nào (XUAT-4.1).

use serde_json::Value;

/// Vị trí (byte) từng khối trong BIN; mỗi khối là một bufferView riêng, đều căn 4 byte.
pub const VT_VI_TRI: usize = 0; // POSITION   f32 VEC3 × 3 = 36
pub const VT_KHOP: usize = 36; // JOINTS_0   u8  VEC4 × 3 = 12
pub const VT_TRONG_SO: usize = 48; // WEIGHTS_0 f32 VEC4 × 3 = 48
pub const VT_HINH: usize = 96; // morph POSITION f32 VEC3 × 3 = 36
pub const VT_IBM: usize = 132; // inverseBind f32 MAT4 × 2 = 128
pub const VT_CHI_SO: usize = 260; // indices u16 × 3 = 6 (+2 đệm)
pub const DAI_BIN: usize = 268;

/// Tam giác nhìn về +Z (ngược chiều kim đồng hồ khi nhìn từ +Z), ngang ngực.
pub const VI_TRI: [[f32; 3]; 3] = [[-0.1, 1.2, 0.0], [0.1, 1.2, 0.0], [0.0, 1.4, 0.0]];
/// Chỉ số khớp (vào skin.joints = [hips, head]).
pub const KHOP: [[u8; 4]; 3] = [[0, 0, 0, 0], [0, 1, 0, 0], [1, 0, 0, 0]];
/// Trọng số đúng (tổng mỗi đỉnh = 1).
pub const TRONG_SO_DUNG: [[f32; 4]; 3] = [[1.0, 0.0, 0.0, 0.0], [0.5, 0.5, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]];
/// Độ dời morph target "vui": đẩy cả tam giác 1 cm về +Z.
pub const HINH: [f32; 3] = [0.0, 0.0, 0.01];
/// Vị trí thế giới của hips và head ở tư thế nghỉ (để dựng inverseBind).
pub const GOC_KHOP: [[f32; 3]; 2] = [[0.0, 1.0, 0.0], [0.0, 1.6, 0.0]];

fn day_f32(ra: &mut Vec<u8>, x: &[f32]) {
    for v in x { ra.extend(v.to_le_bytes()); }
}

/// Dựng chunk BIN với trọng số cho trước (mẫu hỏng đổi trọng số ở đây).
pub fn bin_voi(trong_so: [[f32; 4]; 3]) -> Vec<u8> {
    let mut b = Vec::with_capacity(DAI_BIN);
    VI_TRI.iter().for_each(|p| day_f32(&mut b, p));
    KHOP.iter().for_each(|k| b.extend(k));
    trong_so.iter().for_each(|w| day_f32(&mut b, w));
    (0..3).for_each(|_| day_f32(&mut b, &HINH));
    for g in GOC_KHOP {
        // Ma trận cột-trước: dịch ngược −g.
        day_f32(&mut b, &[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -g[0], -g[1], -g[2], 1.0]);
    }
    for i in [0u16, 1, 2] { b.extend(i.to_le_bytes()); }
    b.extend([0, 0]);
    debug_assert_eq!(b.len(), DAI_BIN);
    b
}

/// BIN của mẫu đúng.
pub fn bin_dung() -> Vec<u8> {
    bin_voi(TRONG_SO_DUNG)
}

/// Đóng gói GLB: header 12 byte + chunk JSON (đệm ' ') + chunk BIN (đệm 0).
pub fn dong_goi_glb(json: &Value, bin: &[u8]) -> Vec<u8> {
    let mut j = serde_json::to_vec(json).expect("JSON tự dựng luôn ghi được");
    while j.len() % 4 != 0 { j.push(b' '); }
    let mut bn = bin.to_vec();
    while bn.len() % 4 != 0 { bn.push(0); }
    let tong = 12 + 8 + j.len() + if bn.is_empty() { 0 } else { 8 + bn.len() };
    let mut v = Vec::with_capacity(tong);
    for x in [0x4654_6C67u32, 2, tong as u32, j.len() as u32, 0x4E4F_534A] { v.extend(x.to_le_bytes()); }
    v.extend(j);
    if !bn.is_empty() {
        for x in [bn.len() as u32, 0x004E_4942] { v.extend(x.to_le_bytes()); }
        v.extend(bn);
    }
    v
}
