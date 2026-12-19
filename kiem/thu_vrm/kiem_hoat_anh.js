// Kiểm 5: chạy AnimationMixer vài khung, không NaN. Không gọi vrm.update (nó ghi đè xương thô từ xương chuẩn hoá).
import { AnimationMixer } from 'three';
import { cap_nhat_xuong, chup_luoi, hop_bao, dich_chuyen } from './luoi.js';

// Chiều cao hộp bao lệch > 20 % so với nghỉ = lưới nổ/co (bắt lỗi mà không cần lưới tham chiếu).
const NGUONG_LECH_CAO = 0.2;

const SO_KHUNG = 9;

function nan_xuong(vrm) {
  let nan = 0;
  vrm.scene.traverse((o) => {
    if (o.isSkinnedMesh) for (const x of o.skeleton.boneMatrices) if (!Number.isFinite(x)) nan++;
  });
  return nan;
}

function chay_mot(vrm, clip) {
  const mixer = new AnimationMixer(vrm.scene);
  const hanh_dong = mixer.clipAction(clip);
  hanh_dong.play();
  mixer.update(0);
  cap_nhat_xuong(vrm);
  const dau = chup_luoi(vrm);
  const cao0 = hop_bao(dau).cao_y;
  let cao_min = cao0, cao_max = cao0;
  const dich_khung = [];
  const buoc = clip.duration / (SO_KHUNG - 1);
  let nan = 0, dich_lon = 0;
  for (let k = 1; k < SO_KHUNG; k++) {
    mixer.update(buoc);
    cap_nhat_xuong(vrm);
    const c = chup_luoi(vrm);
    nan += hop_bao(c).so_nan + nan_xuong(vrm);
    const d = dich_chuyen(dau, c).lon_nhat_mm;
    dich_khung.push(d);
    dich_lon = Math.max(dich_lon, d);
    const cao = hop_bao(c).cao_y;
    cao_min = Math.min(cao_min, cao); cao_max = Math.max(cao_max, cao);
  }
  hanh_dong.stop();
  mixer.uncacheClip(clip);
  const lech = Math.max(Math.abs(cao_min - cao0), Math.abs(cao_max - cao0)) / cao0;
  return { ten: clip.name, giay: clip.duration, so_track: clip.tracks.length, so_khung_do: SO_KHUNG, so_nan: nan, dich_lon_nhat_mm: dich_lon,
    dich_lon_nhat_moi_khung_mm: dich_khung, cao_nghi_m: cao0, cao_min_m: cao_min, cao_max_m: cao_max, lech_cao_ty_le: lech,
    nguong_lech_cao: NGUONG_LECH_CAO, dat: nan === 0 && dich_lon > 0 && lech <= NGUONG_LECH_CAO };
}

export function kiem_hoat_anh(gltf, vrm) {
  const ds = gltf.animations || [];
  if (ds.length === 0) return { co: false, ghi_chu: 'không có hoạt ảnh trong file', chi_tiet: [], dat: true };
  const chi_tiet = ds.map((c) => chay_mot(vrm, c));
  return { co: true, chi_tiet, dat: chi_tiet.every((c) => c.dat) };
}
