#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
fn fill_0(mut v0: &Rc<Vec<std::cell::Cell<i32>>>, mut v1: i32) -> () {
    loop {
        let v2: bool = v1 < 256i32;
        if v2 {
            v0[v1 as usize].set(0i32);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn fill_1(mut v0: &Rc<Vec<std::cell::Cell<i32>>>, mut v1: i32) -> () {
    loop {
        let v2: bool = v1 < 256i32;
        if v2 {
            v0[v1 as usize].set(-1i32);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn fill_2(mut v0: &Rc<Vec<std::cell::Cell<bool>>>, mut v1: i32) -> () {
    loop {
        let v2: bool = v1 < 256i32;
        if v2 {
            v0[v1 as usize].set(false);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn fill_3(mut v0: &Rc<Vec<std::cell::Cell<bool>>>, mut v1: i32) -> () {
    loop {
        let v2: bool = v1 < 8281i32;
        if v2 {
            v0[v1 as usize].set(true);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn fill_4(mut v0: &Rc<Vec<std::cell::Cell<bool>>>, mut v1: i32) -> () {
    loop {
        let v2: bool = v1 < 8281i32;
        if v2 {
            v0[v1 as usize].set(false);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn props_end_6(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32) -> i32 {
    let b_ref = b.borrow();
    loop {
        let mut c: u8 = b_ref[v1 as usize];
        let v3: bool = c == 253u8;
        if v3 {
            let i_v4: i32 = v1.wrapping_add(2i32);
            v1 = i_v4;
            continue;
        } else {
            let v6: bool = c == 254u8;
            let v8: bool = if v6 {
                true
            } else {
                let v7: bool = c == 255u8;
                v7
            };
            if v8 {
                return v1;
            } else {
                let i_v9: i32 = v1.wrapping_add(1i32);
                v1 = i_v9;
                continue;
            }
        }
    }
}
fn prop_7(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut v2: i32) -> i32 {
    let b_ref = b.borrow();
    loop {
        let v3: u8 = b_ref[v1 as usize];
        let v4: bool = v3 == 253u8;
        let mut at: i32 = if v4 {
            let v5: i32 = v1.wrapping_add(1i32);
            v5
        } else {
            v1
        };
        let v7: bool = v2 == 0i32;
        if v7 {
            let v8: u8 = b_ref[at as usize];
            let v9: i32 = (v8 as i32);
            return v9;
        } else {
            let mut i: i32 = at.wrapping_add(1i32);
            let mut k: i32 = v2.wrapping_sub(1i32);
            (v1, v2) = (i, k);
            continue;
        }
    }
}
fn prop_count_from_8(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut stop: i32, mut v3: i32) -> i32 {
    let b_ref = b.borrow();
    loop {
        let v4: bool = v1 >= stop;
        if v4 {
            return v3;
        } else {
            let v5: u8 = b_ref[v1 as usize];
            let v6: bool = v5 == 253u8;
            if v6 {
                let i_v7: i32 = v1.wrapping_add(2i32);
                let total_v8: i32 = v3.wrapping_add(1i32);
                (v1, v3) = (i_v7, total_v8);
                continue;
            } else {
                let i_v10: i32 = v1.wrapping_add(1i32);
                let total_v11: i32 = v3.wrapping_add(1i32);
                (v1, v3) = (i_v10, total_v11);
                continue;
            }
        }
    }
}
fn tile_attributes_9(mut m_v0: &Rc<RefCell<Vec<u8>>>, mut m_v1: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v2: i32, mut m_v3: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v4: i32, mut m_v5: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v6: i32, mut m_v7: &Rc<Vec<std::cell::Cell<i32>>>, mut m_v8: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v9: i32, mut m_v10: &Rc<Vec<std::cell::Cell<bool>>>, mut m_v11: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v12: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v13: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v14: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v15: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v16: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v17: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v18: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v19: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v20: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v21: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v22: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v23: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v24: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v25: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v26: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v27: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v28: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v29: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v30: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v31: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v32: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v33: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v34: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v35: &Rc<Vec<std::cell::Cell<bool>>>, mut n_v36: i32, mut n_v37: i32, mut n_v38: i32, mut count: i32, mut k_v40: i32) -> () {
    loop {
        let v41: bool = k_v40 >= 0i32;
        let v43: bool = if v41 {
            let v42: bool = k_v40 < count;
            v42
        } else {
            false
        };
        if v43 {
            let v44: i32 = prop_7(m_v0, n_v37, k_v40);
            let v45: bool = v44 == 3i32;
            let mut offset: i32 = if v45 {
                let k_v46: i32 = k_v40.wrapping_add(1i32);
                let v47: i32 = prop_7(m_v0, n_v37, k_v46);
                let v48: i32 = v47.wrapping_rem(2i32);
                let v49: bool = v48 == 1i32;
                if v49 {
                    t_v22[n_v36 as usize].set(true);
                    ()
                };
                let v50: i32 = k_v40.wrapping_add(5i32);
                v50
            } else {
                let v51: bool = v44 == 9i32;
                if v51 {
                    let k_v52: i32 = k_v40.wrapping_add(1i32);
                    let v53: i32 = prop_7(m_v0, n_v37, k_v52);
                    let k_v54: i32 = k_v52.wrapping_add(1i32);
                    let v55: i32 = prop_7(m_v0, n_v37, k_v54);
                    let v56: i32 = 256i32.wrapping_mul(v55);
                    let v57: i32 = v53.wrapping_add(v56);
                    let v58: bool = v57 >= 0i32;
                    let v60: bool = if v58 {
                        let v59: bool = v57 < 65536i32;
                        v59
                    } else {
                        false
                    };
                    if v60 {
                        let v61: i32 = v57.wrapping_shr((5i32) as u32);
                        let v62: u32 = m_v5[v61 as usize].get();
                        let v63: i32 = v57 & 31i32;
                        let v64: u32 = 1u32.wrapping_shl((v63) as u32);
                        let v65: u32 = v62 & v64;
                        let v66: bool = v65 != 0u32;
                        if v66 {
                            t_v17[n_v36 as usize].set(true);
                            ()
                        };
                        let v67: u32 = m_v1[v61 as usize].get();
                        let v68: u32 = v67 & v64;
                        let v69: bool = v68 != 0u32;
                        if v69 {
                            t_v18[n_v36 as usize].set(true);
                            ()
                        };
                        let v70: u32 = m_v3[v61 as usize].get();
                        let v71: u32 = v70 & v64;
                        let v72: bool = v71 != 0u32;
                        if v72 {
                            t_v19[n_v36 as usize].set(true);
                            ()
                        };
                        let v73: bool = m_v10[v57 as usize].get();
                        if v73 {
                            t_v20[n_v36 as usize].set(true);
                            ()
                        };
                        let v74: bool = m_v11[v57 as usize].get();
                        if v74 {
                            t_v21[n_v36 as usize].set(true);
                            ()
                        };
                        let v75: u32 = m_v8[v61 as usize].get();
                        let v76: u32 = v75 & v64;
                        let v77: bool = v76 != 0u32;
                        if v77 {
                            let v78: i32 = t_v26[n_v36 as usize].get();
                            let v79: i32 = v78.wrapping_add(1i32);
                            t_v26[n_v36 as usize].set(v79);
                            ()
                        };
                        let mut speed: i32 = m_v7[v57 as usize].get();
                        let v81: bool = speed > 0i32;
                        if v81 {
                            t_v24[n_v36 as usize].set(speed);
                            ()
                        }
                    };
                    let v82: i32 = k_v40.wrapping_add(3i32);
                    v82
                } else {
                    -1i32
                }
            };
            k_v40 = offset;
            continue;
        }
        return ();
    }
}
fn nearest_tile_below_10(mut kinds: &Rc<Vec<std::cell::Cell<i32>>>, mut v1: i32) -> i32 {
    loop {
        let v2: bool = v1 < 0i32;
        if v2 {
            return -1i32;
        } else {
            let v3: i32 = kinds[v1 as usize].get();
            let v4: bool = v3 == 5i32;
            let v6: bool = if v4 {
                true
            } else {
                let v5: bool = v3 == 14i32;
                v5
            };
            if v6 {
                return v1;
            } else {
                let mut d: i32 = v1.wrapping_sub(1i32);
                v1 = d;
                continue;
            }
        }
    }
}
fn walk_from_5(mut b: &Rc<RefCell<Vec<u8>>>, mut m_v1: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v2: i32, mut m_v3: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v4: i32, mut m_v5: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v6: i32, mut m_v7: &Rc<Vec<std::cell::Cell<i32>>>, mut m_v8: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v9: i32, mut m_v10: &Rc<Vec<std::cell::Cell<bool>>>, mut m_v11: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v12: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v13: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v14: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v15: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v16: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v17: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v18: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v19: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v20: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v21: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v22: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v23: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v24: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v25: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v26: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v27: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v28: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v29: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v30: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v31: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v32: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v33: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v34: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v35: &Rc<Vec<std::cell::Cell<bool>>>, mut v36: i32, mut v37: i32) -> () {
    loop {
        let v38: i32 = (b.borrow().len() as i32);
        let v39: bool = v36 < v38;
        if v39 {
            let mut c: u8 = b.borrow()[v36 as usize];
            let v41: bool = c == 254u8;
            let (mut i_v185, mut depth): (i32, i32) = if v41 {
                let v42: i32 = v36.wrapping_add(1i32);
                let v43: u8 = b.borrow()[v42 as usize];
                let v44: i32 = (v43 as i32);
                let i_v45: i32 = v36.wrapping_add(2i32);
                let n_v46: i32 = v37.wrapping_add(1i32);
                let n_v47: i32 = props_end_6(b, i_v45);
                t_v12[n_v46 as usize].set(v44);
                let v48: bool = v44 == 4i32;
                if v48 {
                    let k_v49: i32 = 0i32;
                    let v50: i32 = prop_7(b, i_v45, k_v49);
                    let k_v51: i32 = 1i32;
                    let v52: i32 = prop_7(b, i_v45, k_v51);
                    let v53: i32 = 256i32.wrapping_mul(v52);
                    let v54: i32 = v50.wrapping_add(v53);
                    t_v13[n_v46 as usize].set(v54);
                    let k_v55: i32 = 2i32;
                    let v56: i32 = prop_7(b, i_v45, k_v55);
                    let k_v57: i32 = 3i32;
                    let v58: i32 = prop_7(b, i_v45, k_v57);
                    let v59: i32 = 256i32.wrapping_mul(v58);
                    let v60: i32 = v56.wrapping_add(v59);
                    t_v14[n_v46 as usize].set(v60);
                    let k_v61: i32 = 4i32;
                    let v62: i32 = prop_7(b, i_v45, k_v61);
                    t_v15[n_v46 as usize].set(v62);
                    ()
                } else {
                    let v63: bool = v44 == 5i32;
                    let v65: bool = if v63 {
                        true
                    } else {
                        let v64: bool = v44 == 14i32;
                        v64
                    };
                    if v65 {
                        t_v23[n_v46 as usize].set(-1i32);
                        let v66: bool = n_v46 >= 1i32;
                        let v70: bool = if v66 {
                            let v67: i32 = n_v46.wrapping_sub(1i32);
                            let v68: i32 = t_v12[v67 as usize].get();
                            let v69: bool = v68 == 4i32;
                            v69
                        } else {
                            false
                        };
                        if v70 {
                            let v71: i32 = n_v46.wrapping_sub(1i32);
                            let v72: i32 = t_v13[v71 as usize].get();
                            let k_v73: i32 = 0i32;
                            let v74: i32 = prop_7(b, i_v45, k_v73);
                            let v75: i32 = v72.wrapping_add(v74);
                            let v76: i32 = v75.wrapping_sub(1933i32);
                            let v77: i32 = t_v14[v71 as usize].get();
                            let k_v78: i32 = 1i32;
                            let v79: i32 = prop_7(b, i_v45, k_v78);
                            let v80: i32 = v77.wrapping_add(v79);
                            let v81: i32 = v80.wrapping_sub(1350i32);
                            let v82: i32 = t_v15[v71 as usize].get();
                            let v83: bool = v82 == 7i32;
                            let v91: bool = if v83 {
                                let v84: bool = v76 >= -45i32;
                                let v86: bool = if v84 {
                                    let v85: bool = v76 <= 45i32;
                                    v85
                                } else {
                                    false
                                };
                                let v88: bool = if v86 {
                                    let v87: bool = v81 >= -45i32;
                                    v87
                                } else {
                                    false
                                };
                                if v88 {
                                    let v89: bool = v81 <= 45i32;
                                    v89
                                } else {
                                    false
                                }
                            } else {
                                false
                            };
                            let mut cell: i32 = if v91 {
                                let v92: i32 = v81.wrapping_add(45i32);
                                let v93: i32 = v92.wrapping_mul(91i32);
                                let v94: i32 = v93.wrapping_add(v76);
                                let v95: i32 = v94.wrapping_add(45i32);
                                v95
                            } else {
                                -1i32
                            };
                            let v97: bool = cell >= 0i32;
                            if v97 {
                                t_v17[n_v46 as usize].set(false);
                                t_v18[n_v46 as usize].set(false);
                                t_v19[n_v46 as usize].set(false);
                                t_v20[n_v46 as usize].set(false);
                                t_v21[n_v46 as usize].set(false);
                                t_v22[n_v46 as usize].set(false);
                                t_v23[n_v46 as usize].set(cell);
                                t_v24[n_v46 as usize].set(0i32);
                                t_v25[n_v46 as usize].set(0i32);
                                t_v26[n_v46 as usize].set(0i32);
                                let total_v98: i32 = 0i32;
                                let mut count: i32 = prop_count_from_8(b, i_v45, n_v47, total_v98);
                                let v100: i32 = t_v12[n_v46 as usize].get();
                                let v101: bool = v100 == 14i32;
                                let mut offset: i32 = if v101 {
                                    6i32
                                } else {
                                    2i32
                                };
                                tile_attributes_9(b, m_v1, m_v2, m_v3, m_v4, m_v5, m_v6, m_v7, m_v8, m_v9, m_v10, m_v11, t_v12, t_v13, t_v14, t_v15, t_v16, t_v17, t_v18, t_v19, t_v20, t_v21, t_v22, t_v23, t_v24, t_v25, t_v26, t_v27, t_v28, t_v29, t_v30, t_v31, t_v32, t_v33, t_v34, t_v35, n_v46, i_v45, n_v47, count, offset)
                            }
                        }
                    } else {
                        let v103: bool = v44 == 6i32;
                        if v103 {
                            let total_v104: i32 = 0i32;
                            let v105: i32 = prop_count_from_8(b, i_v45, n_v47, total_v104);
                            let v106: bool = v105 >= 2i32;
                            let v113: i32 = if v106 {
                                let k_v107: i32 = 0i32;
                                let v108: i32 = prop_7(b, i_v45, k_v107);
                                let k_v109: i32 = 1i32;
                                let v110: i32 = prop_7(b, i_v45, k_v109);
                                let v111: i32 = 256i32.wrapping_mul(v110);
                                let v112: i32 = v108.wrapping_add(v111);
                                v112
                            } else {
                                -1i32
                            };
                            t_v16[n_v46 as usize].set(v113);
                            ()
                        }
                    }
                };
                (n_v47, n_v46)
            } else {
                let v114: bool = c == 255u8;
                if v114 {
                    let v115: bool = v37 >= 0i32;
                    if v115 {
                        let mut kind: i32 = t_v12[v37 as usize].get();
                        let v117: bool = kind == 6i32;
                        if v117 {
                            let mut d: i32 = v37.wrapping_sub(1i32);
                            let mut tile: i32 = nearest_tile_below_10(t_v12, d);
                            let v120: bool = tile >= 0i32;
                            let v123: bool = if v120 {
                                let v121: i32 = t_v23[tile as usize].get();
                                let v122: bool = v121 >= 0i32;
                                v122
                            } else {
                                false
                            };
                            if v123 {
                                let v124: i32 = t_v16[v37 as usize].get();
                                let v125: bool = v124 >= 0i32;
                                let v127: bool = if v125 {
                                    let v126: bool = v124 < 65536i32;
                                    v126
                                } else {
                                    false
                                };
                                if v127 {
                                    let v128: i32 = v124.wrapping_shr((5i32) as u32);
                                    let v129: u32 = m_v5[v128 as usize].get();
                                    let v130: i32 = v124 & 31i32;
                                    let v131: u32 = 1u32.wrapping_shl((v130) as u32);
                                    let v132: u32 = v129 & v131;
                                    let v133: bool = v132 != 0u32;
                                    if v133 {
                                        t_v17[tile as usize].set(true);
                                        ()
                                    };
                                    let v134: u32 = m_v1[v128 as usize].get();
                                    let v135: u32 = v134 & v131;
                                    let v136: bool = v135 != 0u32;
                                    if v136 {
                                        t_v18[tile as usize].set(true);
                                        ()
                                    };
                                    let v137: u32 = m_v3[v128 as usize].get();
                                    let v138: u32 = v137 & v131;
                                    let v139: bool = v138 != 0u32;
                                    if v139 {
                                        t_v19[tile as usize].set(true);
                                        ()
                                    };
                                    let v140: bool = m_v10[v124 as usize].get();
                                    if v140 {
                                        t_v20[tile as usize].set(true);
                                        ()
                                    };
                                    let v141: bool = m_v11[v124 as usize].get();
                                    if v141 {
                                        t_v21[tile as usize].set(true);
                                        ()
                                    };
                                    let v142: u32 = m_v8[v128 as usize].get();
                                    let v143: u32 = v142 & v131;
                                    let v144: bool = v143 != 0u32;
                                    if v144 {
                                        let v145: i32 = t_v26[tile as usize].get();
                                        let v146: i32 = v145.wrapping_add(1i32);
                                        t_v26[tile as usize].set(v146);
                                        ()
                                    };
                                    let v147: i32 = m_v7[v124 as usize].get();
                                    let v148: i32 = t_v25[tile as usize].get();
                                    let v149: bool = v148 == 0i32;
                                    let v151: bool = if v149 {
                                        let v150: bool = v147 > 0i32;
                                        v150
                                    } else {
                                        false
                                    };
                                    if v151 {
                                        t_v25[tile as usize].set(v147);
                                        ()
                                    }
                                }
                            }
                        } else {
                            let v152: bool = kind == 5i32;
                            let v154: bool = if v152 {
                                true
                            } else {
                                let v153: bool = kind == 14i32;
                                v153
                            };
                            let v157: bool = if v154 {
                                let v155: i32 = t_v23[v37 as usize].get();
                                let v156: bool = v155 >= 0i32;
                                v156
                            } else {
                                false
                            };
                            if v157 {
                                let v158: i32 = t_v23[v37 as usize].get();
                                let v159: bool = t_v17[v37 as usize].get();
                                let mut walkable: bool = if v159 {
                                    let v160: bool = t_v18[v37 as usize].get();
                                    let v161: bool = v160 == false;
                                    v161
                                } else {
                                    false
                                };
                                t_v30[v158 as usize].set(walkable);
                                let v163: bool = walkable == false;
                                let v165: bool = if v163 {
                                    true
                                } else {
                                    let v164: bool = t_v20[v37 as usize].get();
                                    v164
                                };
                                let v167: bool = if v165 {
                                    true
                                } else {
                                    let v166: bool = t_v21[v37 as usize].get();
                                    v166
                                };
                                t_v27[v158 as usize].set(v167);
                                let v168: bool = t_v19[v37 as usize].get();
                                t_v28[v158 as usize].set(v168);
                                let v169: bool = t_v20[v37 as usize].get();
                                t_v31[v158 as usize].set(v169);
                                let v170: bool = t_v21[v37 as usize].get();
                                t_v32[v158 as usize].set(v170);
                                let v171: i32 = t_v26[v37 as usize].get();
                                let v172: bool = v171 >= 3i32;
                                t_v33[v158 as usize].set(v172);
                                let v173: bool = t_v22[v37 as usize].get();
                                t_v34[v158 as usize].set(v173);
                                let v174: bool = kind == 14i32;
                                t_v35[v158 as usize].set(v174);
                                let mut attribute_speed: i32 = t_v24[v37 as usize].get();
                                let v176: bool = attribute_speed > 0i32;
                                let v178: i32 = if v176 {
                                    attribute_speed
                                } else {
                                    let v177: i32 = t_v25[v37 as usize].get();
                                    v177
                                };
                                let v179: bool = v178 == 100i32;
                                t_v29[v158 as usize].set(v179);
                                ()
                            }
                        }
                    };
                    let v180: i32 = v36.wrapping_add(1i32);
                    let v181: i32 = v37.wrapping_sub(1i32);
                    (v180, v181)
                } else {
                    let v182: i32 = v36.wrapping_add(1i32);
                    (v182, v37)
                }
            };
            (v36, v37) = (i_v185, depth);
            continue;
        }
        return ();
    }
}
fn closure0() -> Rc<dyn Fn(Rc<RefCell<Vec<u8>>>, Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<i32>>>, Rc<Vec<std::cell::Cell<u32>>>, i32)>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>) -> Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>)>>>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<RefCell<Vec<u8>>>, Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<i32>>>, Rc<Vec<std::cell::Cell<u32>>>, i32)>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>) -> Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>)>>>> = Rc::new(move |mut v0: Rc<RefCell<Vec<u8>>>, mut v1: Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<i32>>>, Rc<Vec<std::cell::Cell<u32>>>, i32)>>>, mut v2: Rc<Vec<std::cell::Cell<bool>>>, mut v3: Rc<Vec<std::cell::Cell<bool>>>| -> Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>)>>> {
        let (mut v4, mut v5, mut v6, mut v7, mut v8, mut v9, mut v10, mut v11, mut v12): (Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<i32>>>, Rc<Vec<std::cell::Cell<u32>>>, i32) = v1.borrow()[0i32 as usize].clone();
        let v13: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
        let v14: i32 = 0i32;
        fill_0(&v13, v14);
        let v15: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
        let v16: i32 = 0i32;
        fill_0(&v15, v16);
        let v17: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
        let v18: i32 = 0i32;
        fill_0(&v17, v18);
        let v19: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
        let v20: i32 = 0i32;
        fill_0(&v19, v20);
        let v21: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
        let v22: i32 = 0i32;
        fill_1(&v21, v22);
        let v23: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 256i32 as usize]);
        let v24: i32 = 0i32;
        fill_2(&v23, v24);
        let v25: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 256i32 as usize]);
        let v26: i32 = 0i32;
        fill_2(&v25, v26);
        let v27: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 256i32 as usize]);
        let v28: i32 = 0i32;
        fill_2(&v27, v28);
        let v29: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 256i32 as usize]);
        let v30: i32 = 0i32;
        fill_2(&v29, v30);
        let v31: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 256i32 as usize]);
        let v32: i32 = 0i32;
        fill_2(&v31, v32);
        let v33: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 256i32 as usize]);
        let v34: i32 = 0i32;
        fill_2(&v33, v34);
        let v35: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
        let v36: i32 = 0i32;
        fill_1(&v35, v36);
        let v37: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
        let v38: i32 = 0i32;
        fill_0(&v37, v38);
        let v39: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
        let v40: i32 = 0i32;
        fill_0(&v39, v40);
        let v41: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
        let v42: i32 = 0i32;
        fill_0(&v41, v42);
        let v43: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
        let v44: i32 = 0i32;
        fill_3(&v43, v44);
        let v45: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
        let v46: i32 = 0i32;
        fill_4(&v45, v46);
        let v47: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
        let v48: i32 = 0i32;
        fill_4(&v47, v48);
        let v49: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
        let v50: i32 = 0i32;
        fill_4(&v49, v50);
        let v51: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
        let v52: i32 = 0i32;
        fill_4(&v51, v52);
        let v53: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
        let v54: i32 = 0i32;
        fill_4(&v53, v54);
        let v55: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
        let v56: i32 = 0i32;
        fill_4(&v55, v56);
        let v57: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
        let v58: i32 = 0i32;
        fill_4(&v57, v58);
        let v59: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
        let v60: i32 = 0i32;
        fill_4(&v59, v60);
        let v61: i32 = 4i32;
        let v62: i32 = -1i32;
        walk_from_5(&v0, &v4, v5, &v6, v7, &v8, v9, &v10, &v11, v12, &v2, &v3, &v13, &v15, &v17, &v19, &v21, &v23, &v25, &v27, &v29, &v31, &v33, &v35, &v37, &v39, &v41, &v43, &v45, &v47, &v49, &v51, &v53, &v55, &v57, &v59, v61, v62);
        let v63: Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>)>>> = Rc::new(RefCell::new(vec![(v43, v45, v47, v49, v51, v53, v55, v57, v59)]));
        v63
    }); } CLOSURE.with(|closure| closure.clone())
}
pub fn map_walk_rows(v0: Rc<RefCell<Vec<u8>>>, v1: Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<i32>>>, Rc<Vec<std::cell::Cell<u32>>>, i32)>>>, v2: Rc<Vec<std::cell::Cell<bool>>>, v3: Rc<Vec<std::cell::Cell<bool>>>) -> Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>)>>> { closure0()(v0, v1, v2, v3) }
