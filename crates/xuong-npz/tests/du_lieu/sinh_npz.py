import sys, numpy as np
ra = sys.argv[1]
m = dict(
    f32=np.array([[1.5, -2.25, 3.0], [0.0, 1e-7, -1e30]], dtype=np.float32),
    f64=np.array([0.1, -2.5, 1e300, np.pi]),
    i32=np.array([-1, 0, 2147483647, -2147483648], dtype=np.int32),
    i64=np.array([[1, -2], [3, 9007199254740993]], dtype=np.int64),
    b=np.array([True, False, True]),
    i8=np.array([-128, 0, 127], dtype=np.int8),
    u=np.array(['abc', 'Tiếng Việt', '']),
    u8=np.array([0, 255], dtype=np.uint8),
    vo_huong=np.float64(2.5),
    chuoi_don=np.array('xin chào'),
    rong=np.zeros((0, 3), dtype=np.float32),
)
np.savez(ra + '/numpy_stored.npz', **m)
np.savez_compressed(ra + '/numpy_nen.npz', **m)
print(np.__version__, {k: (v.dtype.str, v.shape) for k, v in m.items()})
