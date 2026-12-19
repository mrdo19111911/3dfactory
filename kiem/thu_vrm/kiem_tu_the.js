// Kiểm 3: tư thế nghỉ chuẩn hoá (tay ngang, chân thẳng), chiều cao sau skinning, xoay cánh tay làm lưới dịch.
import { Vector3, Quaternion } from 'three';
import { cap_nhat_xuong, chup_luoi, hop_bao, dich_chuyen } from './luoi.js';

export const NGUONG_GOC_DO = 3; // tay ngang: tiêu chí XUAT-3.7 (<= 3 độ)
export const NGUONG_CHAN_DO = 10; // chân: đã đo 7,04 độ ở người thật (chân dạng tự nhiên), giữ như cũ

function vi_tri(vrm, ten) {
  return vrm.humanoid.getNormalizedBoneNode(ten).getWorldPosition(new Vector3());
}

const rad2do = (r) => (r * 180) / Math.PI;

/** Góc (độ) giữa đường thẳng a→b và trục X (không phân biệt chiều). */
function goc_voi_x(vrm, a, b) {
  const d = vi_tri(vrm, b).sub(vi_tri(vrm, a)).normalize();
  return rad2do(Math.acos(Math.min(1, Math.abs(d.x))));
}

/** Góc (độ) giữa a→b và hướng thẳng xuống (-Y). */
function goc_voi_xuong(vrm, a, b) {
  const d = vi_tri(vrm, b).sub(vi_tri(vrm, a)).normalize();
  return rad2do(Math.acos(Math.max(-1, Math.min(1, -d.y))));
}

function thu_xoay_tay(vrm, nghi) {
  const nut = vrm.humanoid.getNormalizedBoneNode('leftUpperArm');
  const q0 = nut.quaternion.clone();
  nut.quaternion.multiply(new Quaternion().setFromAxisAngle(new Vector3(0, 0, 1), -Math.PI / 3));
  vrm.update(0);
  cap_nhat_xuong(vrm);
  const sau = dich_chuyen(nghi, chup_luoi(vrm));
  nut.quaternion.copy(q0);
  vrm.update(0);
  cap_nhat_xuong(vrm);
  const ve = dich_chuyen(nghi, chup_luoi(vrm));
  return { goc_do: -60, ...sau, dich_sau_khi_tra_ve: ve.so_dinh_dich, dat: sau.so_dinh_dich > 0 && ve.so_dinh_dich === 0 };
}

export function kiem_tu_the(vrm) {
  vrm.update(0);
  cap_nhat_xuong(vrm);
  const nghi = chup_luoi(vrm);
  const hb = hop_bao(nghi);
  const tay_trai = goc_voi_x(vrm, 'leftUpperArm', 'leftHand');
  const tay_phai = goc_voi_x(vrm, 'rightUpperArm', 'rightHand');
  const chan_trai = goc_voi_xuong(vrm, 'leftUpperLeg', 'leftFoot');
  const chan_phai = goc_voi_xuong(vrm, 'rightUpperLeg', 'rightFoot');
  const xoay = thu_xoay_tay(vrm, nghi);
  const ngang = Math.max(tay_trai, tay_phai) <= NGUONG_GOC_DO;
  const thang = Math.max(chan_trai, chan_phai) <= NGUONG_CHAN_DO;
  const cao_hop_ly = hb.so_nan === 0 && hb.cao_y > 0.3 && hb.cao_y < 3;
  return {
    nguong_goc_do: NGUONG_GOC_DO, nguong_chan_do: NGUONG_CHAN_DO,
    goc_tay_trai_voi_x_do: tay_trai, goc_tay_phai_voi_x_do: tay_phai,
    goc_chan_trai_voi_xuong_do: chan_trai, goc_chan_phai_voi_xuong_do: chan_phai,
    hop_bao_sau_skinning: hb,
    xoay_tay_trai_60do: xoay,
    tay_ngang: ngang, chan_thang: thang, chieu_cao_hop_ly: cao_hop_ly,
    dat: ngang && thang && cao_hop_ly && xoay.dat,
  };
}
