//! Báo cáo một ca golden: gom `KetQua`, in bảng, `kiem()` panic kèm bảng khi có khoá trượt.

use crate::kieu::{BaoCao, KetQua};

/// Tiêu đề các cột của bảng.
pub const COT: [&str; 7] = ["khoá", "lệch max", "ô lệch max", "rms", "ngưỡng", "đạt", "ghi chú"];

impl BaoCao {
    /// Báo cáo rỗng cho ca `ca` (vd `"loi/gia_fk"`).
    pub fn moi(ca: &str) -> Self {
        BaoCao { ca: ca.to_string(), ket_qua: Vec::new() }
    }

    /// Thêm một kết quả; trả `&mut Self` để nối chuỗi.
    pub fn them(&mut self, kq: KetQua) -> &mut Self {
        self.ket_qua.push(kq);
        self
    }

    /// Mọi khoá đều đạt (báo cáo rỗng → đạt).
    pub fn dat(&self) -> bool {
        self.ket_qua.iter().all(|k| k.dat)
    }

    /// Bảng chữ thuần, cột: khoá | lệch max | ô lệch max | rms | ngưỡng | đạt | ghi chú.
    pub fn bang(&self) -> String {
        let mut hang: Vec<[String; 7]> = vec![COT.map(String::from)];
        for k in &self.ket_qua {
            hang.push([
                k.khoa.clone(),
                format!("{:.3e}", k.lech_max),
                k.o_lech_max.to_string(),
                format!("{:.3e}", k.rms),
                k.nguong.clone(),
                if k.dat { "ĐẠT" } else { "TRƯỢT" }.to_string(),
                k.ghi_chu.clone(),
            ]);
        }
        let mut rong = [0usize; 7];
        for h in &hang {
            for (r, o) in rong.iter_mut().zip(h) {
                *r = (*r).max(o.chars().count());
            }
        }
        let so_dat = self.ket_qua.iter().filter(|k| k.dat).count();
        let mut s = format!("== ca vàng {}: {}/{} khoá đạt ==\n", self.ca, so_dat, self.ket_qua.len());
        for (i, h) in hang.iter().enumerate() {
            let o: Vec<String> = h.iter().zip(rong).map(|(o, r)| format!("{o:<r$}")).collect();
            s.push_str(o.join(" | ").trim_end());
            s.push('\n');
            if i == 0 {
                let gach: Vec<String> = rong.iter().map(|&r| "-".repeat(r)).collect();
                s.push_str(&gach.join("-+-"));
                s.push('\n');
            }
        }
        s
    }

    /// In bảng ra stdout; có khoá trượt → panic kèm bảng.
    pub fn kiem(self) {
        let b = self.bang();
        println!("{b}");
        if !self.dat() {
            panic!("ca vàng {} KHÔNG ĐẠT:\n{b}", self.ca);
        }
    }
}
