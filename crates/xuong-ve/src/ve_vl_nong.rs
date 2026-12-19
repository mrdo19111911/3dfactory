//! Nạp nóng shader của `BoVatLieu` (`shader_nong`) — con của `ve_vl` để dùng được các trường riêng.

use super::*;
use crate::bang_vl::ghep_wgsl_nguon;
use crate::shader_nong::{bat_loi, tep_vl, NguonShader};

/// Các ống vật liệu vừa dựng lại (`BoVatLieu::dung_lai`), chờ `thay_ong`.
pub(crate) struct OngVlMoi(Vec<Ong>);

impl BoVatLieu {
    /// Mọi ống dựng sẵn ở luồng nền đã xong (hoặc không có ống nào đang dựng).
    pub(crate) fn san_xong(&self) -> bool {
        self.san.iter().all(|s| s.1.is_finished())
    }

    /// Dựng lại đủ 6 ống vật liệu (+ ống hai lượt đã có) bằng `nguon` ở luồng gọi, trong error scope, dùng lại bố cục ống/nhóm 1 cũ (ống
    /// chưa từng dựng thì dựng bố cục mới). CHƯA thay ống nào — trả về cho `thay_ong` (tất cả hoặc không).
    /// Gọi khi `san_xong()`: ống dựng sẵn đã xong được nhận vào `ong` trước (như lần đầu gặp vật liệu đó).
    pub(crate) fn dung_lai(&mut self, nguon: &NguonShader) -> Result<OngVlMoi, String> {
        for (ten, h) in std::mem::take(&mut self.san) {
            if let (false, Ok(o)) = (self.ong.iter().any(|o| o.ten == ten), h.join()) {
                self.ong.push(o);
            }
        }
        let mut moi = Vec::with_capacity(TAT_CA.len());
        // ống hai lượt: chỉ ống đã có (ống mép chưa có thì sau này dựng theo bố cục ống đặc, `chi_so_ong_2`)
        let hai: Vec<_> = crate::toc_the::HAI_LUOT.into_iter().filter(|m| self.ong.iter().any(|o| o.ten == m.ten)).collect();
        for m in TAT_CA.into_iter().chain(hai) {
            let cu = self.ong.iter().find(|o| o.ten == m.ten);
            let nhom1 = cu.map_or_else(|| m.nhom_1.map(|n| (n.bo_cuc)(&self.may)), |o| o.nhom1.clone());
            let bo_cuc = match cu {
                Some(o) => o.bo_cuc.clone(),
                None => {
                    let ds: Vec<Option<&wgpu::BindGroupLayout>> = std::iter::once(Some(&self.nhom0_bo_cuc)).chain(nhom1.as_ref().map(Some)).collect();
                    self.may.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(m.ten), bind_group_layouts: &ds, immediate_size: 0 })
                }
            };
            let ong = bat_loi(&self.may, nguon, &["chung", "den_kieu", "den_ham", "bong", tep_vl(m), "den_toc"], || dung_ong_ma(&self.may, &bo_cuc, self.kieu, m, ghep_wgsl_nguon(m, nguon)))?;
            moi.push(Ong { ten: m.ten, ong, bo_cuc, nhom1 });
        }
        Ok(OngVlMoi(moi))
    }

    /// Thay ống theo tên, GIỮ chỉ số (`Muc::ong`, khoá nhóm 1 vẫn đúng; bố cục nhóm 1 dùng lại nên nhóm 1 đã dựng
    /// vẫn hợp). Ống chưa từng có thì thêm cuối.
    pub(crate) fn thay_ong(&mut self, moi: OngVlMoi) {
        for o in moi.0 {
            match self.ong.iter().position(|c| c.ten == o.ten) {
                Some(i) => self.ong[i] = o,
                None => self.ong.push(o),
            }
        }
    }
}
