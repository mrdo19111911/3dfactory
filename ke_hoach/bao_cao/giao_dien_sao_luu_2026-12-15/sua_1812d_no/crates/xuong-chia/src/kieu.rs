//! Kiểu công khai: tham số chia và bảng chia.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSo {
    /// Tam giác có góc lệch (độ, θ = acos(1 − e/2)) lớn hơn mức này thì bị chia 4.
    pub goc_do: f32,
    /// Số lượt chia tối đa (đệ quy). 0 = không chia.
    pub so_luot: u8,
    /// Tam giác có cạnh dài nhất ngắn hơn 2 × mức này (m) thì không chia nữa.
    pub canh_nho_nhat: f32,
    /// Lượt kế tiếp mà làm số tam giác vượt mức này thì dừng trước lượt đó.
    pub tam_toi_da: usize,
    /// Cạnh có góc giữa hai pháp tuyến mặt lớn hơn mức này (độ) là cạnh cứng: đỉnh mới đặt ở trung điểm thẳng.
    pub goc_cung_do: f32,
}

impl Default for ThamSo {
    fn default() -> Self {
        ThamSo { goc_do: 15.0, so_luot: 2, canh_nho_nhat: 0.001, tam_toi_da: 1_500_000, goc_cung_do: 60.0 }
    }
}

/// Bảng chia. Đỉnh 0..so_dinh_goc giữ nguyên chỉ số. Bảng còn dùng được khi vị trí đổi (tư thế) miễn `tam` gốc không đổi.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BangChia {
    pub so_dinh_goc: u32,
    /// Đỉnh mới thứ k (chỉ số so_dinh_goc + k) nằm trên cạnh nối hai đỉnh `cha[k]`; mỗi cha có chỉ số nhỏ hơn đỉnh con.
    pub cha: Vec<[u32; 2]>,
    /// Tam giác sau khi chia, giữ chiều quấn của tam giác gốc.
    pub tam: Vec<[u32; 3]>,
    /// `goc[i]` = tam giác gốc sinh ra `tam[i]`.
    pub goc: Vec<u32>,
    /// true = có lượt bị bỏ vì vượt `tam_toi_da`: lưới dừng ở lượt trước, còn tam giác vượt ngưỡng chưa chia.
    pub cham_tran: bool,
    /// Tam giác gốc (cho `dung_cho`).
    pub(crate) tam_goc: Vec<[u32; 3]>,
    /// Đỉnh đại diện sau khi hàn, cho mọi đỉnh (gốc lẫn mới); luôn `han[v] <= v`.
    pub(crate) han: Vec<u32>,
    /// Tam giác (của lưới từng lượt) có trong danh sách đóng băng; các lượt nối tiếp nhau.
    pub(crate) tam_dong: Vec<[u32; 3]>,
    /// Danh sách đóng băng j (chỉ số vào `tam_dong`) = `ds[ds_dau[j]..ds_dau[j+1]]`; danh sách giống hệt nhau của
    /// cùng một đỉnh hàn được dùng chung.
    pub(crate) ds: Vec<u32>,
    pub(crate) ds_dau: Vec<u32>,
    /// Đỉnh mới k: danh sách của đầu a = `ds_cua[2k]`, đầu b = `ds_cua[2k+1]` (đầu xếp theo id đã hàn; mọi đỉnh
    /// trên cùng cạnh đã hàn dùng chung); `KHONG` = trung điểm thẳng (cạnh biên / cứng).
    pub(crate) ds_cua: Vec<u32>,
    /// Lượt i kết thúc ở (số đỉnh, số `tam_dong`, số danh sách).
    pub(crate) luot: Vec<[u32; 3]>,
}

impl BangChia {
    pub fn khong_chia(&self) -> bool {
        self.cha.is_empty()
    }

    /// Số tam giác gốc.
    pub fn so_tam_goc(&self) -> usize {
        self.tam_goc.len()
    }

    pub fn so_dinh(&self) -> usize {
        self.so_dinh_goc as usize + self.cha.len()
    }

    /// Tam giác gốc mà bảng này được lập cho (để bên gọi biết bảng còn đúng topology không).
    pub fn dung_cho(&self, tam: &[[u32; 3]]) -> bool {
        self.tam_goc == tam
    }

    /// Thuộc tính khác (uv, trọng số da…): đỉnh gốc chép nguyên, đỉnh mới = `tron(cha0, cha1)`.
    /// `goc` dài hơn `so_dinh_goc` thì phần thừa bị bỏ; ngắn hơn thì kết quả dừng ở đỉnh mới đầu tiên thiếu cha.
    pub fn noi_suy<T: Clone>(&self, goc: &[T], tron: impl Fn(&T, &T) -> T) -> Vec<T> {
        let n = goc.len().min(self.so_dinh_goc as usize);
        let mut ra = Vec::with_capacity(n + self.cha.len());
        ra.extend_from_slice(&goc[..n]);
        if n < self.so_dinh_goc as usize {
            return ra;
        }
        for &[a, b] in &self.cha {
            let v = tron(&ra[a as usize], &ra[b as usize]);
            ra.push(v);
        }
        ra
    }
}
