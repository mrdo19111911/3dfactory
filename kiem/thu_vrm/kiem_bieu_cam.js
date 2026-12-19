// Kiểm 4: mỗi biểu cảm = 1 phải làm dịch đỉnh > 0,1 mm.
// File KHÔNG có biểu cảm = thiếu dữ liệu (chờ miền Mặt), không phải lỗi nạp: trạng thái 'khong_co', không tính vào so_loi.
// File CÓ biểu cảm mà có cái không dịch đỉnh = lỗi thật.
import { cap_nhat_xuong, chup_luoi, dich_chuyen } from './luoi.js';

export function kiem_bieu_cam(vrm) {
  const ql = vrm.expressionManager;
  const ds = ql ? ql.expressions.map((e) => e.expressionName) : [];
  if (ds.length === 0) return { co: false, trang_thai: 'khong_co', ghi_chu: 'file không có biểu cảm (dữ liệu, chờ miền Mặt)', danh_sach: [], chi_tiet: [], dat: true };
  ql.resetValues();
  vrm.update(0);
  cap_nhat_xuong(vrm);
  const nghi = chup_luoi(vrm);
  const chi_tiet = [];
  for (const ten of ds) {
    ql.resetValues();
    ql.setValue(ten, 1);
    ql.update();
    cap_nhat_xuong(vrm);
    chi_tiet.push({ ten, ...dich_chuyen(nghi, chup_luoi(vrm), 0.0001) });
  }
  ql.resetValues();
  ql.update();
  cap_nhat_xuong(vrm);
  const khong_dich = chi_tiet.filter((c) => c.so_dinh_dich === 0).map((c) => c.ten);
  return { co: true, trang_thai: 'co', danh_sach: ds, chi_tiet, khong_dich_dinh: khong_dich, dat: khong_dich.length === 0 };
}
