// Ghi JSON vào <pre id="ket_qua"> và đặt document.title: XONG dat / XONG truot / LOI.
const KIEM = ['nap', 'humanoid', 'tu_the', 'luoi', 'bieu_cam', 'hoat_anh', 've'];

export function ghi_ket_qua(ket) {
  let tieu_de;
  if (ket.loi_ngoai_le) {
    tieu_de = 'LOI';
  } else {
    ket.tom_tat = Object.fromEntries(KIEM.map((k) => [k, ket[k] ? !!ket[k].dat : false]));
    const khong_bc = ket.bieu_cam && ket.bieu_cam.trang_thai === 'khong_co';
    ket.bieu_cam_trang_thai = khong_bc ? 'khong_co' : 'co';
    tieu_de = !Object.values(ket.tom_tat).every(Boolean) ? 'XONG truot' : khong_bc ? 'XONG dat_thieu_bieu_cam' : 'XONG dat';
  }
  ket.ket_luan = tieu_de;
  document.getElementById('ket_qua').textContent = JSON.stringify(ket, null, 1).replace(/[\u0080-\uffff]/g, (c) => '\\u' + c.charCodeAt(0).toString(16).padStart(4, '0'));
  document.title = tieu_de;
}
