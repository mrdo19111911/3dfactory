//! Lỗi của crate GLB (thông báo tiếng Việt).
use std::fmt;

/// Mọi lỗi đọc/ghi/tách GLB.
#[derive(Clone, Debug, PartialEq)]
pub enum LoiGlb {
    /// Phần chưa cài đặt (thân giả), kèm ID mục checklist.
    ChuaLam(String),
    /// Đầu vào sai (độ dài không chia hết số thành phần, chỉ số thưa sai, mime lạ, JSON không phải object…).
    DauVaoSai(String),
    /// Giá trị NaN/inf ở ô `vi_tri` (chỉ số trong mảng phẳng).
    KhongHuuHan { vi_tri: usize },
    /// Vượt giới hạn định dạng (cỡ > 4 GiB, số phần tử > u32…).
    QuaLon(String),
    /// File ngắn hơn cần thiết.
    QuaNgan { can: usize, co: usize },
    /// 4 byte đầu không phải "glTF".
    SaiMagic(u32),
    /// Phiên bản GLB khác 2.
    SaiPhienBan(u32),
    /// Độ dài ghi ở header khác cỡ thật của file.
    SaiDoDai { header: u32, thuc: usize },
    /// Độ dài chunk thứ `chunk` không chia hết cho 4.
    KhongCan4 { chunk: usize, dai: u32 },
    /// Chunk thứ `chunk` tràn ra ngoài file.
    ChunkTran { chunk: usize },
    /// Chunk thứ `chunk` có kiểu sai (chunk 0 phải JSON, chunk 1 phải BIN).
    SaiKieuChunk { chunk: usize, kieu: u32 },
    /// JSON không phải UTF-8 hoặc không parse được.
    JsonHong(String),
    /// Lỗi khi đọc nội dung glTF (crate gltf) hoặc tệp.
    Doc(String),
}

impl fmt::Display for LoiGlb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiGlb::ChuaLam(m) => write!(f, "GLB: chưa cài đặt ({m})"),
            LoiGlb::DauVaoSai(m) => write!(f, "GLB: đầu vào sai: {m}"),
            LoiGlb::KhongHuuHan { vi_tri } => write!(f, "GLB: mảng có NaN/inf ở ô {vi_tri}"),
            LoiGlb::QuaLon(m) => write!(f, "GLB: vượt giới hạn định dạng: {m}"),
            LoiGlb::QuaNgan { can, co } => write!(f, "GLB: file quá ngắn (cần ≥ {can} byte, có {co})"),
            LoiGlb::SaiMagic(m) => write!(f, "GLB: sai magic 0x{m:08X} (phải là \"glTF\")"),
            LoiGlb::SaiPhienBan(v) => write!(f, "GLB: phiên bản {v} không hỗ trợ (chỉ đọc bản 2)"),
            LoiGlb::SaiDoDai { header, thuc } => {
                write!(f, "GLB: header ghi độ dài {header} byte nhưng file có {thuc} byte")
            }
            LoiGlb::KhongCan4 { chunk, dai } => write!(f, "GLB: chunk {chunk} dài {dai} byte, không chia hết cho 4"),
            LoiGlb::ChunkTran { chunk } => write!(f, "GLB: chunk {chunk} tràn ra ngoài file"),
            LoiGlb::SaiKieuChunk { chunk, kieu } => {
                let mong = if *chunk == 0 { "JSON" } else { "BIN" };
                write!(f, "GLB: chunk {chunk} có kiểu 0x{kieu:08X}, phải là {mong}")
            }
            LoiGlb::JsonHong(m) => write!(f, "GLB: JSON hỏng: {m}"),
            LoiGlb::Doc(m) => write!(f, "GLB: lỗi đọc: {m}"),
        }
    }
}

impl std::error::Error for LoiGlb {}
