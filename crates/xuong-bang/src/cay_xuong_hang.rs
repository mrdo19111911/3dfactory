//! Các hàng cần hiện của cây xương (thuần dữ liệu, không egui; chuyển từ `muc_xuong::hang_hien` cũ).
//! Không lọc: đi cây theo chiều sâu (cha trước con), bỏ con cháu của xương đang gập.
//! Có lọc: danh sách phẳng những xương khớp tên. Bộ đệm dùng lại giữa các khung (O(n), không cấp phát sau khung đầu).
use crate::kieu::XuongXem;
use crate::loc::khop_loc;

/// Một hàng: chỉ số xương, độ sâu, có con không.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HangCay {
    pub xuong: u32,
    pub sau: u32,
    pub co_con: bool,
}

#[derive(Clone, Debug, Default)]
pub struct CayHang {
    /// Danh sách con dạng CSR: con của i = `con[dau[i]..dau[i+1]]`.
    dau: Vec<u32>,
    con: Vec<u32>,
    con_tro: Vec<u32>,
    cho: Vec<(u32, u32)>,
    pub hang: Vec<HangCay>,
}

impl CayHang {
    /// Dựng `hang`. `gap[i]` = xương i đang gập (thiếu = mở). `loc` đã viết thường. Cha không hợp lệ (≥ chính nó)
    /// thì coi là gốc.
    pub fn dung(&mut self, xuong: &[XuongXem], gap: &[bool], loc: &str) {
        self.hang.clear();
        let n = xuong.len();
        if !loc.is_empty() {
            let khop = (0..n).filter(|&i| khop_loc(&xuong[i].ten, loc));
            self.hang.extend(khop.map(|i| HangCay { xuong: i as u32, sau: 0, co_con: false }));
            return;
        }
        let cha_hop_le = |i: usize| xuong[i].cha.filter(|&c| c < i);
        self.dau.clear();
        self.dau.resize(n + 1, 0);
        for i in 0..n {
            if let Some(c) = cha_hop_le(i) {
                self.dau[c + 1] += 1;
            }
        }
        for i in 0..n {
            self.dau[i + 1] += self.dau[i];
        }
        self.con.clear();
        self.con.resize(self.dau[n] as usize, 0);
        self.con_tro.clear();
        self.con_tro.extend_from_slice(&self.dau[..n]);
        for i in 0..n {
            if let Some(c) = cha_hop_le(i) {
                self.con[self.con_tro[c] as usize] = i as u32;
                self.con_tro[c] += 1;
            }
        }
        self.cho.clear();
        self.cho.extend((0..n).rev().filter(|&i| cha_hop_le(i).is_none()).map(|i| (i as u32, 0)));
        while let Some((i, sau)) = self.cho.pop() {
            let (a, b) = (self.dau[i as usize] as usize, self.dau[i as usize + 1] as usize);
            self.hang.push(HangCay { xuong: i, sau, co_con: b > a });
            if !gap.get(i as usize).copied().unwrap_or(false) {
                self.cho.extend(self.con[a..b].iter().rev().map(|&c| (c, sau + 1)));
            }
        }
    }
}
