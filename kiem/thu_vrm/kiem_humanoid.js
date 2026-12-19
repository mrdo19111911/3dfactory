// Kiểm 2: đủ 15 xương bắt buộc của VRM 1.0.
export const XUONG_BAT_BUOC = [
  'hips', 'spine', 'head',
  'leftUpperArm', 'leftLowerArm', 'leftHand', 'rightUpperArm', 'rightLowerArm', 'rightHand',
  'leftUpperLeg', 'leftLowerLeg', 'leftFoot', 'rightUpperLeg', 'rightLowerLeg', 'rightFoot',
];

export function kiem_humanoid(vrm) {
  const h = vrm.humanoid;
  const co = [], thieu = [];
  for (const t of XUONG_BAT_BUOC) (h.getNormalizedBoneNode(t) ? co : thieu).push(t);
  const tat_ca = Object.keys(h.humanBones || {}).filter((t) => h.getNormalizedBoneNode(t));
  return { so_bat_buoc: XUONG_BAT_BUOC.length, co, thieu, tong_xuong_co: tat_ca.length, dat: thieu.length === 0 };
}
