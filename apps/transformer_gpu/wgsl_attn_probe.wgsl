struct SpiralIo {
  code: i32,
  lanes: u32,
  heap_words_per_lane: u32,
  lane_base: u32,
  heap_overflow: atomic<u32>,
}
@group(0) @binding(0) var<storage, read_write> spiral_io: SpiralIo;
@group(0) @binding(2) var<storage, read_write> spiral_results: array<i32>;
var<private> spiral_lane: u32 = 0u;
@group(0) @binding(3) var<storage, read> spiral_input: array<u32>;
fn sp_row_dot_2(p0: u32, p1: u32, p2: f32, p3: u32, p4: u32, p5: f32) -> f32 {
    var base_v0: u32 = p0;
    var x_v1: u32 = p1;
    var inv_v2: f32 = p2;
    var row_v3: u32 = p3;
    var v4: u32 = p4;
    var v5: f32 = p5;
    loop {
        var v6: u32 = 0u;
        v6 = spiral_input[0u];
        var v7: bool = false;
        v7 = (v4 == v6);
        if (v7) {
            return v5;
        } else {
            var v8: u32 = 0u;
            v8 = spiral_input[5u];
            var v9: u32 = 0u;
            v9 = spiral_input[0u];
            var v10: u32 = 0u;
            v10 = (v8 * v9);
            var v11: u32 = 0u;
            v11 = (7u + v10);
            var backend_v12: u32 = 0u;
            backend_v12 = (v11 + v4);
            var backend_v13: u32 = 0u;
            backend_v13 = spiral_input[backend_v12];
            var v14: f32 = 0.0f;
            v14 = bitcast<f32>(backend_v13);
            var backend_v15: u32 = 0u;
            backend_v15 = (x_v1 + v4);
            var backend_v16: u32 = 0u;
            backend_v16 = spiral_input[backend_v15];
            var v17: f32 = 0.0f;
            v17 = bitcast<f32>(backend_v16);
            var v18: f32 = 0.0f;
            v18 = (inv_v2 * v17);
            var xb_v19: f32 = 0.0f;
            xb_v19 = (v14 * v18);
            var j_v20: u32 = 0u;
            j_v20 = (v4 + 1u);
            var v21: u32 = 0u;
            v21 = spiral_input[0u];
            var v22: u32 = 0u;
            v22 = (row_v3 * v21);
            var v23: u32 = 0u;
            v23 = (base_v0 + v22);
            var backend_v24: u32 = 0u;
            backend_v24 = (v23 + v4);
            var backend_v25: u32 = 0u;
            backend_v25 = spiral_input[backend_v24];
            var v26: f32 = 0.0f;
            v26 = bitcast<f32>(backend_v25);
            var s_v27: f32 = 0.0f;
            s_v27 = fma(v26, xb_v19, v5);
            v4 = j_v20;
            v5 = s_v27;
            continue;
        }
    }
    return 0.0f;
}
fn sp_sum_squares_4(p0: u32, p1: u32, p2: f32) -> f32 {
    var x_v0: u32 = p0;
    var v1: u32 = p1;
    var v2: f32 = p2;
    loop {
        var v3: u32 = 0u;
        v3 = spiral_input[0u];
        var v4: bool = false;
        v4 = (v1 == v3);
        if (v4) {
            return v2;
        } else {
            var backend_v5: u32 = 0u;
            backend_v5 = (x_v0 + v1);
            var backend_v6: u32 = 0u;
            backend_v6 = spiral_input[backend_v5];
            var v_v7: f32 = 0.0f;
            v_v7 = bitcast<f32>(backend_v6);
            var j_v8: u32 = 0u;
            j_v8 = (v1 + 1u);
            var s_v9: f32 = 0.0f;
            s_v9 = fma(v_v7, v_v7, v2);
            v1 = j_v8;
            v2 = s_v9;
            continue;
        }
    }
    return 0.0f;
}
fn sp_inv_rms_3(p0: u32) -> f32 {
    var x_v0: u32 = p0;
    var j_v1: u32 = 0u;
    j_v1 = 0u;
    var s_v2: f32 = 0.0f;
    s_v2 = 0.0f;
    var v3: f32 = 0.0f;
    v3 = sp_sum_squares_4(x_v0, j_v1, s_v2);
    var v4: u32 = 0u;
    v4 = spiral_input[0u];
    var v5: f32 = 0.0f;
    v5 = f32(v4);
    var v6: f32 = 0.0f;
    v6 = (v3 / v5);
    var shifted_v7: f32 = 0.0f;
    shifted_v7 = (v6 + 1E-05f);
    var v8: f32 = 0.0f;
    v8 = sqrt(shifted_v7);
    return (1.0f / v8);
}
fn sp_proj_1(p0: u32, p1: u32, p2: u32) -> f32 {
    var base_v0: u32 = p0;
    var v1: u32 = p1;
    var row_v2: u32 = p2;
    var v3: u32 = 0u;
    v3 = (v1 + 1u);
    var v4: u32 = 0u;
    v4 = spiral_input[0u];
    var v5: u32 = 0u;
    v5 = (v3 * v4);
    var x_v6: u32 = 0u;
    x_v6 = (7u + v5);
    var inv_v7: f32 = 0.0f;
    inv_v7 = sp_inv_rms_3(x_v6);
    var j_v8: u32 = 0u;
    j_v8 = 0u;
    var s_v9: f32 = 0.0f;
    s_v9 = 0.0f;
    return sp_row_dot_2(base_v0, x_v6, inv_v7, row_v2, j_v8, s_v9);
}
fn sp_rope_at_0(p0: u32, p1: u32, p2: u32) -> f32 {
    var base_v0: u32 = p0;
    var pos_v1: u32 = p1;
    var v2: u32 = p2;
    var v3: u32 = 0u;
    v3 = (v2 % 2u);
    var even_v4: u32 = 0u;
    even_v4 = (v2 - v3);
    var v5: u32 = 0u;
    v5 = arrayLength(&spiral_input);
    var v6: u32 = 0u;
    v6 = spiral_input[6u];
    var v7: u32 = 0u;
    v7 = spiral_input[0u];
    var v8: u32 = 0u;
    v8 = (v6 * v7);
    var v9: u32 = 0u;
    v9 = (v5 - v8);
    var v10: u32 = 0u;
    v10 = spiral_input[0u];
    var v11: u32 = 0u;
    v11 = (pos_v1 * v10);
    var v12: u32 = 0u;
    v12 = (v9 + v11);
    var at_v13: u32 = 0u;
    at_v13 = (v12 + even_v4);
    var backend_v14: u32 = 0u;
    backend_v14 = spiral_input[at_v13];
    var c_v15: f32 = 0.0f;
    c_v15 = bitcast<f32>(backend_v14);
    var backend_v16: u32 = 0u;
    backend_v16 = (at_v13 + 1u);
    var backend_v17: u32 = 0u;
    backend_v17 = spiral_input[backend_v16];
    var s_v18: f32 = 0.0f;
    s_v18 = bitcast<f32>(backend_v17);
    var v0_v19: f32 = 0.0f;
    v0_v19 = sp_proj_1(base_v0, pos_v1, even_v4);
    var row_v20: u32 = 0u;
    row_v20 = (even_v4 + 1u);
    var v1_v21: f32 = 0.0f;
    v1_v21 = sp_proj_1(base_v0, pos_v1, row_v20);
    var v22: bool = false;
    v22 = (v2 == even_v4);
    if (v22) {
        return fma(v0_v19, c_v15, -(v1_v21 * s_v18));
    } else {
        return fma(v0_v19, s_v18, v1_v21 * c_v15);
    }
}
fn sp_score_dot_7(p0: u32, p1: u32, p2: f32) -> f32 {
    var t_v0: u32 = p0;
    var i_v1: u32 = p1;
    var v2: f32 = p2;
    loop {
        var v3: u32 = 0u;
        v3 = spiral_input[0u];
        var v4: u32 = 0u;
        v4 = spiral_input[3u];
        var v5: u32 = 0u;
        v5 = (v3 / v4);
        var v6: bool = false;
        v6 = (i_v1 == v5);
        if (v6) {
            return v2;
        } else {
            var i_v7: u32 = 0u;
            i_v7 = (i_v1 + 1u);
            var v8: u32 = 0u;
            v8 = spiral_input[5u];
            var v9: u32 = 0u;
            v9 = spiral_input[0u];
            var v10: u32 = 0u;
            v10 = (v8 * v9);
            var v11: u32 = 0u;
            v11 = (7u + v10);
            var v12: u32 = 0u;
            v12 = spiral_input[2u];
            var v13: u32 = 0u;
            v13 = spiral_input[0u];
            var v14: u32 = 0u;
            v14 = (v12 * v13);
            var base_v15: u32 = 0u;
            base_v15 = (v11 + v14);
            var pos_v16: u32 = 0u;
            pos_v16 = 1u;
            var v17: f32 = 0.0f;
            v17 = sp_rope_at_0(base_v15, pos_v16, i_v1);
            var v18: u32 = 0u;
            v18 = spiral_input[5u];
            var v19: u32 = 0u;
            v19 = spiral_input[0u];
            var v20: u32 = 0u;
            v20 = (v18 * v19);
            var v21: u32 = 0u;
            v21 = (7u + v20);
            var v22: u32 = 0u;
            v22 = spiral_input[2u];
            var v23: u32 = 0u;
            v23 = spiral_input[0u];
            var v24: u32 = 0u;
            v24 = (v22 * v23);
            var v25: u32 = 0u;
            v25 = (v21 + v24);
            var v26: u32 = 0u;
            v26 = spiral_input[2u];
            var v27: u32 = 0u;
            v27 = spiral_input[0u];
            var v28: u32 = 0u;
            v28 = (v26 * v27);
            var v29: u32 = 0u;
            v29 = spiral_input[0u];
            var v30: u32 = 0u;
            v30 = (v28 * v29);
            var base_v31: u32 = 0u;
            base_v31 = (v25 + v30);
            var v32: f32 = 0.0f;
            v32 = sp_rope_at_0(base_v31, t_v0, i_v1);
            var s_v33: f32 = 0.0f;
            s_v33 = fma(v17, v32, v2);
            i_v1 = i_v7;
            v2 = s_v33;
            continue;
        }
    }
    return 0.0f;
}
fn sp_score_6(p0: u32) -> f32 {
    var t_v0: u32 = p0;
    var v1: u32 = 0u;
    v1 = spiral_input[0u];
    var v2: u32 = 0u;
    v2 = spiral_input[3u];
    var v3: u32 = 0u;
    v3 = (v1 / v2);
    var width_v4: f32 = 0.0f;
    width_v4 = f32(v3);
    var i_v5: u32 = 0u;
    i_v5 = 0u;
    var s_v6: f32 = 0.0f;
    s_v6 = 0.0f;
    var v7: f32 = 0.0f;
    v7 = sp_score_dot_7(t_v0, i_v5, s_v6);
    var v8: f32 = 0.0f;
    v8 = sqrt(width_v4);
    return (v7 / v8);
}
fn sp_att_of_5(p0: u32) -> f32 {
    var v0: u32 = p0;
    var t_v1: u32 = 0u;
    t_v1 = 0u;
    var v2: f32 = 0.0f;
    v2 = sp_score_6(t_v1);
    var t_v3: u32 = 0u;
    t_v3 = 1u;
    var v4: f32 = 0.0f;
    v4 = sp_score_6(t_v3);
    var v5: bool = false;
    v5 = (v2 > v4);
    var mx_v6: f32 = 0.0f;
    if (v5) {
        mx_v6 = v2;
    } else {
        mx_v6 = v4;
    }
    var e0_v7: f32 = 0.0f;
    e0_v7 = exp(v2 - mx_v6);
    var e1_v8: f32 = 0.0f;
    e1_v8 = exp(v4 - mx_v6);
    var total_v9: f32 = 0.0f;
    total_v9 = (e0_v7 + e1_v8);
    var v10: bool = false;
    v10 = (v0 == 0u);
    if (v10) {
        return (e0_v7 / total_v9);
    } else {
        return (e1_v8 / total_v9);
    }
}
fn sp_out_of_8(p0: u32) -> f32 {
    var row_v0: u32 = p0;
    var t_v1: u32 = 0u;
    t_v1 = 0u;
    var v2: f32 = 0.0f;
    v2 = sp_att_of_5(t_v1);
    var v3: u32 = 0u;
    v3 = spiral_input[5u];
    var v4: u32 = 0u;
    v4 = spiral_input[0u];
    var v5: u32 = 0u;
    v5 = (v3 * v4);
    var v6: u32 = 0u;
    v6 = (7u + v5);
    var v7: u32 = 0u;
    v7 = spiral_input[2u];
    var v8: u32 = 0u;
    v8 = spiral_input[0u];
    var v9: u32 = 0u;
    v9 = (v7 * v8);
    var v10: u32 = 0u;
    v10 = (v6 + v9);
    var v11: u32 = 0u;
    v11 = spiral_input[2u];
    var v12: u32 = 0u;
    v12 = spiral_input[0u];
    var v13: u32 = 0u;
    v13 = (v11 * v12);
    var v14: u32 = 0u;
    v14 = spiral_input[0u];
    var v15: u32 = 0u;
    v15 = (v13 * v14);
    var v16: u32 = 0u;
    v16 = (v10 + v15);
    var v17: u32 = 0u;
    v17 = spiral_input[2u];
    var v18: u32 = 0u;
    v18 = spiral_input[0u];
    var v19: u32 = 0u;
    v19 = (v17 * v18);
    var v20: u32 = 0u;
    v20 = spiral_input[0u];
    var v21: u32 = 0u;
    v21 = spiral_input[4u];
    var v22: u32 = 0u;
    v22 = (v20 * v21);
    var v23: u32 = 0u;
    v23 = spiral_input[3u];
    var v24: u32 = 0u;
    v24 = (v22 / v23);
    var v25: u32 = 0u;
    v25 = (v19 * v24);
    var base_v26: u32 = 0u;
    base_v26 = (v16 + v25);
    var pos_v27: u32 = 0u;
    pos_v27 = 0u;
    var v28: f32 = 0.0f;
    v28 = sp_proj_1(base_v26, pos_v27, row_v0);
    var s0_v29: f32 = 0.0f;
    s0_v29 = fma(v2, v28, 0.0f);
    var t_v30: u32 = 0u;
    t_v30 = 1u;
    var v31: f32 = 0.0f;
    v31 = sp_att_of_5(t_v30);
    var v32: u32 = 0u;
    v32 = spiral_input[5u];
    var v33: u32 = 0u;
    v33 = spiral_input[0u];
    var v34: u32 = 0u;
    v34 = (v32 * v33);
    var v35: u32 = 0u;
    v35 = (7u + v34);
    var v36: u32 = 0u;
    v36 = spiral_input[2u];
    var v37: u32 = 0u;
    v37 = spiral_input[0u];
    var v38: u32 = 0u;
    v38 = (v36 * v37);
    var v39: u32 = 0u;
    v39 = (v35 + v38);
    var v40: u32 = 0u;
    v40 = spiral_input[2u];
    var v41: u32 = 0u;
    v41 = spiral_input[0u];
    var v42: u32 = 0u;
    v42 = (v40 * v41);
    var v43: u32 = 0u;
    v43 = spiral_input[0u];
    var v44: u32 = 0u;
    v44 = (v42 * v43);
    var v45: u32 = 0u;
    v45 = (v39 + v44);
    var v46: u32 = 0u;
    v46 = spiral_input[2u];
    var v47: u32 = 0u;
    v47 = spiral_input[0u];
    var v48: u32 = 0u;
    v48 = (v46 * v47);
    var v49: u32 = 0u;
    v49 = spiral_input[0u];
    var v50: u32 = 0u;
    v50 = spiral_input[4u];
    var v51: u32 = 0u;
    v51 = (v49 * v50);
    var v52: u32 = 0u;
    v52 = spiral_input[3u];
    var v53: u32 = 0u;
    v53 = (v51 / v52);
    var v54: u32 = 0u;
    v54 = (v48 * v53);
    var base_v55: u32 = 0u;
    base_v55 = (v45 + v54);
    var pos_v56: u32 = 0u;
    pos_v56 = 1u;
    var v57: f32 = 0.0f;
    v57 = sp_proj_1(base_v55, pos_v56, row_v0);
    return fma(v31, v57, s0_v29);
}
fn spiral_main() -> i32 {
    var l_v0: u32 = 0u;
    l_v0 = spiral_lane;
    var d_v1: u32 = 0u;
    d_v1 = spiral_input[0u];
    var v2: u32 = 0u;
    v2 = spiral_input[0u];
    var v3: u32 = 0u;
    v3 = spiral_input[4u];
    var v4: u32 = 0u;
    v4 = (v2 * v3);
    var v5: u32 = 0u;
    v5 = spiral_input[3u];
    var kv_v6: u32 = 0u;
    kv_v6 = (v4 / v5);
    var v7: bool = false;
    v7 = (l_v0 < d_v1);
    if (v7) {
        var v8: u32 = 0u;
        v8 = spiral_input[5u];
        var v9: u32 = 0u;
        v9 = spiral_input[0u];
        var v10: u32 = 0u;
        v10 = (v8 * v9);
        var v11: u32 = 0u;
        v11 = (7u + v10);
        var v12: u32 = 0u;
        v12 = spiral_input[2u];
        var v13: u32 = 0u;
        v13 = spiral_input[0u];
        var v14: u32 = 0u;
        v14 = (v12 * v13);
        var base_v15: u32 = 0u;
        base_v15 = (v11 + v14);
        var pos_v16: u32 = 0u;
        pos_v16 = 1u;
        var backend_v17: f32 = 0.0f;
        backend_v17 = sp_rope_at_0(base_v15, pos_v16, l_v0);
        var v18: u32 = 0u;
        v18 = bitcast<u32>(backend_v17);
        return bitcast<i32>(v18);
    } else {
        var v20: u32 = 0u;
        v20 = (d_v1 + kv_v6);
        var v21: bool = false;
        v21 = (l_v0 < v20);
        if (v21) {
            var v22: u32 = 0u;
            v22 = spiral_input[5u];
            var v23: u32 = 0u;
            v23 = spiral_input[0u];
            var v24: u32 = 0u;
            v24 = (v22 * v23);
            var v25: u32 = 0u;
            v25 = (7u + v24);
            var v26: u32 = 0u;
            v26 = spiral_input[2u];
            var v27: u32 = 0u;
            v27 = spiral_input[0u];
            var v28: u32 = 0u;
            v28 = (v26 * v27);
            var v29: u32 = 0u;
            v29 = (v25 + v28);
            var v30: u32 = 0u;
            v30 = spiral_input[2u];
            var v31: u32 = 0u;
            v31 = spiral_input[0u];
            var v32: u32 = 0u;
            v32 = (v30 * v31);
            var v33: u32 = 0u;
            v33 = spiral_input[0u];
            var v34: u32 = 0u;
            v34 = (v32 * v33);
            var base_v35: u32 = 0u;
            base_v35 = (v29 + v34);
            var pos_v36: u32 = 0u;
            pos_v36 = 1u;
            var i_v37: u32 = 0u;
            i_v37 = (l_v0 - d_v1);
            var backend_v38: f32 = 0.0f;
            backend_v38 = sp_rope_at_0(base_v35, pos_v36, i_v37);
            var v39: u32 = 0u;
            v39 = bitcast<u32>(backend_v38);
            return bitcast<i32>(v39);
        } else {
            var v41: u32 = 0u;
            v41 = (v20 + 2u);
            var v42: bool = false;
            v42 = (l_v0 < v41);
            if (v42) {
                var v43: u32 = 0u;
                v43 = (l_v0 - d_v1);
                var t_v44: u32 = 0u;
                t_v44 = (v43 - kv_v6);
                var backend_v45: f32 = 0.0f;
                backend_v45 = sp_att_of_5(t_v44);
                var v46: u32 = 0u;
                v46 = bitcast<u32>(backend_v45);
                return bitcast<i32>(v46);
            } else {
                var v48: u32 = 0u;
                v48 = spiral_input[0u];
                var v49: u32 = 0u;
                v49 = spiral_input[3u];
                var v50: u32 = 0u;
                v50 = (v48 / v49);
                var v51: u32 = 0u;
                v51 = (v41 + v50);
                var v52: bool = false;
                v52 = (l_v0 < v51);
                if (v52) {
                    var v53: u32 = 0u;
                    v53 = (l_v0 - d_v1);
                    var v54: u32 = 0u;
                    v54 = (v53 - kv_v6);
                    var i_v55: u32 = 0u;
                    i_v55 = (v54 - 2u);
                    var backend_v56: f32 = 0.0f;
                    backend_v56 = sp_out_of_8(i_v55);
                    var v57: u32 = 0u;
                    v57 = bitcast<u32>(backend_v56);
                    return bitcast<i32>(v57);
                } else {
                    return 0i;
                }
            }
        }
    }
}
// spiral-workgroup-size 64
const spiral_workgroup_size: u32 = 64u;
@compute @workgroup_size(spiral_workgroup_size)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
  let lane_count = max(spiral_io.lanes, 1u);
  let lane = spiral_io.lane_base + invocation.x;
  if (lane >= lane_count) { return; }
  spiral_lane = lane;
  let result = spiral_main();
  spiral_results[spiral_lane] = result;
  if (spiral_lane == 0u) { spiral_io.code = result; }
}
