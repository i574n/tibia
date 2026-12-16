#include "cuda_layer_iso.hpp"
__device__ unsigned int word_7(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = v0[v1];
    return v2;
}
__device__ unsigned int dim_of_6(unsigned int * v0){
    unsigned int v1;
    v1 = 0u;
    return word_7(v0, v1);
}
__device__ unsigned int hs_of_5(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_6(v0);
    unsigned int v2;
    v2 = 3u;
    unsigned int v3;
    v3 = word_7(v0, v2);
    unsigned int v4;
    v4 = v1 / v3;
    return v4;
}
__device__ unsigned int kv_mul_of_8(unsigned int * v0){
    unsigned int v1;
    v1 = 3u;
    unsigned int v2;
    v2 = word_7(v0, v1);
    unsigned int v3;
    v3 = 4u;
    unsigned int v4;
    v4 = word_7(v0, v3);
    unsigned int v5;
    v5 = v2 / v4;
    return v5;
}
__device__ unsigned int rms_base_13(unsigned int * v0){
    unsigned int v1;
    v1 = 5u;
    unsigned int v2;
    v2 = word_7(v0, v1);
    unsigned int v3;
    v3 = dim_of_6(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = 7u + v4;
    return v5;
}
__device__ unsigned int layers_of_14(unsigned int * v0){
    unsigned int v1;
    v1 = 2u;
    return word_7(v0, v1);
}
__device__ unsigned int wq_base_12(unsigned int * v0){
    unsigned int v1;
    v1 = rms_base_13(v0);
    unsigned int v2;
    v2 = layers_of_14(v0);
    unsigned int v3;
    v3 = dim_of_6(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int wk_base_23(unsigned int * v0){
    unsigned int v1;
    v1 = wq_base_12(v0);
    unsigned int v2;
    v2 = layers_of_14(v0);
    unsigned int v3;
    v3 = dim_of_6(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = dim_of_6(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int kv_dim_of_24(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_6(v0);
    unsigned int v2;
    v2 = 4u;
    unsigned int v3;
    v3 = word_7(v0, v2);
    unsigned int v4;
    v4 = v1 * v3;
    unsigned int v5;
    v5 = 3u;
    unsigned int v6;
    v6 = word_7(v0, v5);
    unsigned int v7;
    v7 = v4 / v6;
    return v7;
}
__device__ unsigned int wv_base_22(unsigned int * v0){
    unsigned int v1;
    v1 = wk_base_23(v0);
    unsigned int v2;
    v2 = layers_of_14(v0);
    unsigned int v3;
    v3 = dim_of_6(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_24(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int wo_base_21(unsigned int * v0){
    unsigned int v1;
    v1 = wv_base_22(v0);
    unsigned int v2;
    v2 = layers_of_14(v0);
    unsigned int v3;
    v3 = dim_of_6(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_24(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int ffn_rms_base_20(unsigned int * v0){
    unsigned int v1;
    v1 = wo_base_21(v0);
    unsigned int v2;
    v2 = layers_of_14(v0);
    unsigned int v3;
    v3 = dim_of_6(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = dim_of_6(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int w1_base_19(unsigned int * v0){
    unsigned int v1;
    v1 = ffn_rms_base_20(v0);
    unsigned int v2;
    v2 = layers_of_14(v0);
    unsigned int v3;
    v3 = dim_of_6(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int hidden_of_25(unsigned int * v0){
    unsigned int v1;
    v1 = 1u;
    return word_7(v0, v1);
}
__device__ unsigned int w2_base_18(unsigned int * v0){
    unsigned int v1;
    v1 = w1_base_19(v0);
    unsigned int v2;
    v2 = layers_of_14(v0);
    unsigned int v3;
    v3 = dim_of_6(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_25(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int w3_base_17(unsigned int * v0){
    unsigned int v1;
    v1 = w2_base_18(v0);
    unsigned int v2;
    v2 = layers_of_14(v0);
    unsigned int v3;
    v3 = dim_of_6(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_25(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int rope_base_16(unsigned int * v0){
    unsigned int v1;
    v1 = w3_base_17(v0);
    unsigned int v2;
    v2 = layers_of_14(v0);
    unsigned int v3;
    v3 = dim_of_6(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_25(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    unsigned int v8;
    v8 = dim_of_6(v0);
    unsigned int v9;
    v9 = v7 + v8;
    unsigned int v10;
    v10 = 6u;
    unsigned int v11;
    v11 = word_7(v0, v10);
    unsigned int v12;
    v12 = hs_of_5(v0);
    unsigned int v13;
    v13 = v11 * v12;
    unsigned int v14;
    v14 = v9 + v13;
    return v14;
}
__device__ float weight_26(unsigned int * v0, unsigned int v1){
    float v2;
    v2 = __uint_as_float(v0[v1]);
    return v2;
}
__device__ float qkv_dot_28(unsigned int * v0, unsigned int v1, unsigned int v2, float v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        unsigned int v7;
        v7 = dim_of_6(v0);
        bool v8;
        v8 = v5 == v7;
        if (v8){
            return v6;
        } else {
            unsigned int v9;
            v9 = v4 * v7;
            unsigned int v10;
            v10 = v1 + v9;
            unsigned int v11;
            v11 = v10 + v5;
            float v12;
            v12 = weight_26(v0, v11);
            unsigned int v13;
            v13 = rms_base_13(v0);
            unsigned int v14;
            v14 = v13 + v5;
            float v15;
            v15 = weight_26(v0, v14);
            unsigned int v16;
            v16 = v2 + v5;
            float v17;
            v17 = weight_26(v0, v16);
            float v18;
            v18 = v3 * v17;
            float v19;
            v19 = v15 * v18;
            unsigned int v20;
            v20 = v5 + 1u;
            float v21;
            v21 = fmaf(v12, v19, v6);
            {
                unsigned int * tmp0 = v0;
                unsigned int tmp1 = v1;
                unsigned int tmp2 = v2;
                float tmp3 = v3;
                unsigned int tmp4 = v4;
                unsigned int tmp5 = v20;
                float tmp6 = v21;
                v0 = tmp0;
                v1 = tmp1;
                v2 = tmp2;
                v3 = tmp3;
                v4 = tmp4;
                v5 = tmp5;
                v6 = tmp6;
            }
            continue;
        }
    }
}
__device__ unsigned int emb_of_pos_29(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = v1 + 1u;
    unsigned int v3;
    v3 = dim_of_6(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = 7u + v4;
    return v5;
}
__device__ float sum_squares_w_30(unsigned int * v0, unsigned int v1, unsigned int v2, float v3){
    while (1) {
        unsigned int v4;
        v4 = dim_of_6(v0);
        bool v5;
        v5 = v2 == v4;
        if (v5){
            return v3;
        } else {
            unsigned int v6;
            v6 = v1 + v2;
            float v7;
            v7 = weight_26(v0, v6);
            unsigned int v8;
            v8 = v2 + 1u;
            float v9;
            v9 = fmaf(v7, v7, v3);
            {
                unsigned int * tmp7 = v0;
                unsigned int tmp8 = v1;
                unsigned int tmp9 = v8;
                float tmp10 = v9;
                v0 = tmp7;
                v1 = tmp8;
                v2 = tmp9;
                v3 = tmp10;
            }
            continue;
        }
    }
}
__device__ float inv_of_31(unsigned int * v0, float v1){
    unsigned int v2;
    v2 = dim_of_6(v0);
    float v3;
    v3 = v1 / (float)v2;
    float v4;
    v4 = v3 + 1E-05f;
    float v5;
    v5 = 1.0f / sqrtf(v4);
    return v5;
}
__device__ float proj_27(unsigned int * v0, unsigned int v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = emb_of_pos_29(v0, v2);
    unsigned int v5;
    v5 = 0u;
    float v6;
    v6 = 0.0f;
    float v7;
    v7 = sum_squares_w_30(v0, v4, v5, v6);
    float v8;
    v8 = inv_of_31(v0, v7);
    unsigned int v9;
    v9 = 0u;
    float v10;
    v10 = 0.0f;
    return qkv_dot_28(v0, v1, v4, v8, v3, v9, v10);
}
__device__ float rope_at_15(unsigned int * v0, unsigned int v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = v3 % 2u;
    unsigned int v5;
    v5 = v3 - v4;
    unsigned int v6;
    v6 = rope_base_16(v0);
    unsigned int v7;
    v7 = dim_of_6(v0);
    unsigned int v8;
    v8 = v2 * v7;
    unsigned int v9;
    v9 = v6 + v8;
    unsigned int v10;
    v10 = v9 + v5;
    float v11;
    v11 = weight_26(v0, v10);
    unsigned int v12;
    v12 = v10 + 1u;
    float v13;
    v13 = weight_26(v0, v12);
    float v14;
    v14 = proj_27(v0, v1, v2, v5);
    unsigned int v15;
    v15 = v5 + 1u;
    float v16;
    v16 = proj_27(v0, v1, v2, v15);
    bool v17;
    v17 = v3 == v5;
    if (v17){
        float v18;
        v18 = fmaf(v14, v11, -__fmul_rn(v16, v13));
        return v18;
    } else {
        float v19;
        v19 = fmaf(v14, v13, __fmul_rn(v16, v11));
        return v19;
    }
}
__device__ float score_dot_11(unsigned int * v0, unsigned int v1, unsigned int v2, unsigned int v3, float v4){
    while (1) {
        unsigned int v5;
        v5 = hs_of_5(v0);
        bool v6;
        v6 = v3 == v5;
        if (v6){
            return v4;
        } else {
            unsigned int v7;
            v7 = wq_base_12(v0);
            unsigned int v8;
            v8 = 1u;
            unsigned int v9;
            v9 = v1 * v5;
            unsigned int v10;
            v10 = v9 + v3;
            float v11;
            v11 = rope_at_15(v0, v7, v8, v10);
            unsigned int v12;
            v12 = wk_base_23(v0);
            unsigned int v13;
            v13 = kv_mul_of_8(v0);
            unsigned int v14;
            v14 = v1 / v13;
            unsigned int v15;
            v15 = v14 * v5;
            unsigned int v16;
            v16 = v15 + v3;
            float v17;
            v17 = rope_at_15(v0, v12, v2, v16);
            unsigned int v18;
            v18 = v3 + 1u;
            float v19;
            v19 = fmaf(v11, v17, v4);
            {
                unsigned int * tmp11 = v0;
                unsigned int tmp12 = v1;
                unsigned int tmp13 = v2;
                unsigned int tmp14 = v18;
                float tmp15 = v19;
                v0 = tmp11;
                v1 = tmp12;
                v2 = tmp13;
                v3 = tmp14;
                v4 = tmp15;
            }
            continue;
        }
    }
}
__device__ float score_10(unsigned int * v0, unsigned int v1, unsigned int v2){
    unsigned int v3;
    v3 = hs_of_5(v0);
    unsigned int v4;
    v4 = 0u;
    float v5;
    v5 = 0.0f;
    float v6;
    v6 = score_dot_11(v0, v1, v2, v4, v5);
    float v7;
    v7 = v6 / sqrtf((float)v3);
    return v7;
}
__device__ float att_of_9(unsigned int * v0, unsigned int v1, unsigned int v2){
    unsigned int v3;
    v3 = 0u;
    float v4;
    v4 = score_10(v0, v1, v3);
    unsigned int v5;
    v5 = 1u;
    float v6;
    v6 = score_10(v0, v1, v5);
    bool v7;
    v7 = v4 > v6;
    float v8;
    if (v7){
        v8 = v4;
    } else {
        v8 = v6;
    }
    float v9;
    v9 = v4 - v8;
    float v10;
    v10 = expf(v9);
    float v11;
    v11 = v6 - v8;
    float v12;
    v12 = expf(v11);
    float v13;
    v13 = v10 + v12;
    bool v14;
    v14 = v2 == 0u;
    if (v14){
        float v15;
        v15 = v10 / v13;
        return v15;
    } else {
        float v16;
        v16 = v12 / v13;
        return v16;
    }
}
__device__ float attn_row_4(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = hs_of_5(v0);
    unsigned int v3;
    v3 = v1 / v2;
    unsigned int v4;
    v4 = kv_mul_of_8(v0);
    unsigned int v5;
    v5 = v3 / v4;
    unsigned int v6;
    v6 = v5 * v2;
    unsigned int v7;
    v7 = v1 % v2;
    unsigned int v8;
    v8 = v6 + v7;
    unsigned int v9;
    v9 = 0u;
    float v10;
    v10 = att_of_9(v0, v3, v9);
    unsigned int v11;
    v11 = 1u;
    float v12;
    v12 = att_of_9(v0, v3, v11);
    unsigned int v13;
    v13 = wv_base_22(v0);
    unsigned int v14;
    v14 = 0u;
    float v15;
    v15 = proj_27(v0, v13, v14, v8);
    unsigned int v16;
    v16 = wv_base_22(v0);
    unsigned int v17;
    v17 = 1u;
    float v18;
    v18 = proj_27(v0, v16, v17, v8);
    float v19;
    v19 = fmaf(v10, v15, 0.0f);
    float v20;
    v20 = fmaf(v12, v18, v19);
    return v20;
}
__device__ unsigned int ref_base_35(unsigned int * v0){
    unsigned int v1;
    v1 = rope_base_16(v0);
    unsigned int v2;
    v2 = 6u;
    unsigned int v3;
    v3 = word_7(v0, v2);
    unsigned int v4;
    v4 = dim_of_6(v0);
    unsigned int v5;
    v5 = v3 * v4;
    unsigned int v6;
    v6 = v1 + v5;
    return v6;
}
__device__ float ref_cell_34(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = ref_base_35(v0);
    unsigned int v3;
    v3 = v2 + v1;
    return weight_26(v0, v3);
}
__device__ float wo_dot_33(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, float v4){
    while (1) {
        unsigned int v5;
        v5 = dim_of_6(v0);
        bool v6;
        v6 = v3 == v5;
        if (v6){
            return v4;
        } else {
            unsigned int v7;
            v7 = wo_base_21(v0);
            unsigned int v8;
            v8 = v2 * v5;
            unsigned int v9;
            v9 = v7 + v8;
            unsigned int v10;
            v10 = v9 + v3;
            float v11;
            v11 = weight_26(v0, v10);
            float v12;
            v12 = ref_cell_34(v0, v3);
            unsigned int v13;
            v13 = v3 + 1u;
            float v14;
            v14 = fmaf(v11, v12, v4);
            {
                unsigned int * tmp16 = v0;
                float * tmp17 = v1;
                unsigned int tmp18 = v2;
                unsigned int tmp19 = v13;
                float tmp20 = v14;
                v0 = tmp16;
                v1 = tmp17;
                v2 = tmp18;
                v3 = tmp19;
                v4 = tmp20;
            }
            continue;
        }
    }
}
__device__ float x1_row_32(unsigned int * v0, float * v1, unsigned int v2){
    unsigned int v3;
    v3 = 1u;
    unsigned int v4;
    v4 = emb_of_pos_29(v0, v3);
    unsigned int v5;
    v5 = v4 + v2;
    float v6;
    v6 = weight_26(v0, v5);
    unsigned int v7;
    v7 = 0u;
    float v8;
    v8 = 0.0f;
    float v9;
    v9 = wo_dot_33(v0, v1, v2, v7, v8);
    float v10;
    v10 = v6 + v9;
    return v10;
}
__device__ unsigned int x1_at_37(unsigned int * v0){
    return dim_of_6(v0);
}
__device__ float sum_squares_b_38(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, float v4){
    while (1) {
        unsigned int v5;
        v5 = dim_of_6(v0);
        bool v6;
        v6 = v3 == v5;
        if (v6){
            return v4;
        } else {
            unsigned int v7;
            v7 = v2 + v3;
            float v8;
            v8 = ref_cell_34(v0, v7);
            unsigned int v9;
            v9 = v3 + 1u;
            float v10;
            v10 = fmaf(v8, v8, v4);
            {
                unsigned int * tmp21 = v0;
                float * tmp22 = v1;
                unsigned int tmp23 = v2;
                unsigned int tmp24 = v9;
                float tmp25 = v10;
                v0 = tmp21;
                v1 = tmp22;
                v2 = tmp23;
                v3 = tmp24;
                v4 = tmp25;
            }
            continue;
        }
    }
}
__device__ float ffn_dot_39(unsigned int * v0, float * v1, unsigned int v2, float v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        unsigned int v7;
        v7 = dim_of_6(v0);
        bool v8;
        v8 = v5 == v7;
        if (v8){
            return v6;
        } else {
            unsigned int v9;
            v9 = v4 * v7;
            unsigned int v10;
            v10 = v2 + v9;
            unsigned int v11;
            v11 = v10 + v5;
            float v12;
            v12 = weight_26(v0, v11);
            unsigned int v13;
            v13 = ffn_rms_base_20(v0);
            unsigned int v14;
            v14 = v13 + v5;
            float v15;
            v15 = weight_26(v0, v14);
            unsigned int v16;
            v16 = x1_at_37(v0);
            unsigned int v17;
            v17 = v16 + v5;
            float v18;
            v18 = ref_cell_34(v0, v17);
            float v19;
            v19 = v3 * v18;
            float v20;
            v20 = v15 * v19;
            unsigned int v21;
            v21 = v5 + 1u;
            float v22;
            v22 = fmaf(v12, v20, v6);
            {
                unsigned int * tmp26 = v0;
                float * tmp27 = v1;
                unsigned int tmp28 = v2;
                float tmp29 = v3;
                unsigned int tmp30 = v4;
                unsigned int tmp31 = v21;
                float tmp32 = v22;
                v0 = tmp26;
                v1 = tmp27;
                v2 = tmp28;
                v3 = tmp29;
                v4 = tmp30;
                v5 = tmp31;
                v6 = tmp32;
            }
            continue;
        }
    }
}
__device__ float hb_row_36(unsigned int * v0, float * v1, unsigned int v2){
    unsigned int v3;
    v3 = x1_at_37(v0);
    unsigned int v4;
    v4 = 0u;
    float v5;
    v5 = 0.0f;
    float v6;
    v6 = sum_squares_b_38(v0, v1, v3, v4, v5);
    float v7;
    v7 = inv_of_31(v0, v6);
    unsigned int v8;
    v8 = w1_base_19(v0);
    unsigned int v9;
    v9 = 0u;
    float v10;
    v10 = 0.0f;
    float v11;
    v11 = ffn_dot_39(v0, v1, v8, v7, v2, v9, v10);
    unsigned int v12;
    v12 = w3_base_17(v0);
    unsigned int v13;
    v13 = 0u;
    float v14;
    v14 = 0.0f;
    float v15;
    v15 = ffn_dot_39(v0, v1, v12, v7, v2, v13, v14);
    float v16;
    v16 = __fadd_rn(1.0f, expf(-v11));
    float v17;
    v17 = 1.0f / v16;
    float v18;
    v18 = v11 * v17;
    float v19;
    v19 = v18 * v15;
    return v19;
}
__device__ unsigned int hb_at_42(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_6(v0);
    unsigned int v2;
    v2 = 2u * v1;
    return v2;
}
__device__ float w2_dot_41(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, float v4){
    while (1) {
        unsigned int v5;
        v5 = hidden_of_25(v0);
        bool v6;
        v6 = v3 == v5;
        if (v6){
            return v4;
        } else {
            unsigned int v7;
            v7 = w2_base_18(v0);
            unsigned int v8;
            v8 = v2 * v5;
            unsigned int v9;
            v9 = v7 + v8;
            unsigned int v10;
            v10 = v9 + v3;
            float v11;
            v11 = weight_26(v0, v10);
            unsigned int v12;
            v12 = hb_at_42(v0);
            unsigned int v13;
            v13 = v12 + v3;
            float v14;
            v14 = ref_cell_34(v0, v13);
            unsigned int v15;
            v15 = v3 + 1u;
            float v16;
            v16 = fmaf(v11, v14, v4);
            {
                unsigned int * tmp33 = v0;
                float * tmp34 = v1;
                unsigned int tmp35 = v2;
                unsigned int tmp36 = v15;
                float tmp37 = v16;
                v0 = tmp33;
                v1 = tmp34;
                v2 = tmp35;
                v3 = tmp36;
                v4 = tmp37;
            }
            continue;
        }
    }
}
__device__ float x2_row_40(unsigned int * v0, float * v1, unsigned int v2){
    unsigned int v3;
    v3 = x1_at_37(v0);
    unsigned int v4;
    v4 = v3 + v2;
    float v5;
    v5 = ref_cell_34(v0, v4);
    unsigned int v6;
    v6 = 0u;
    float v7;
    v7 = 0.0f;
    float v8;
    v8 = w2_dot_41(v0, v1, v2, v6, v7);
    float v9;
    v9 = v5 + v8;
    return v9;
}
__device__ float stage_value_3(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    bool v4;
    v4 = v2 == 0u;
    if (v4){
        return attn_row_4(v0, v3);
    } else {
        bool v6;
        v6 = v2 == 1u;
        if (v6){
            return x1_row_32(v0, v1, v3);
        } else {
            bool v8;
            v8 = v2 == 2u;
            if (v8){
                return hb_row_36(v0, v1, v3);
            } else {
                return x2_row_40(v0, v1, v3);
            }
        }
    }
}
__device__ void lane_body_2(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = threadIdx.x + blockIdx.x * blockDim.x;
    unsigned int v6;
    v6 = v4 - v3;
    bool v7;
    v7 = v5 < v6;
    if (v7){
        float v8;
        v8 = stage_value_3(v1, v0, v2, v5);
        v0[v3 + v5] = v8;
        return ;
    } else {
        return ;
    }
}
extern "C" __global__ void cuda_device_entry0(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4) {
    spiral_arena_enter();
    return lane_body_2(v0, v1, v2, v3, v4);
}
void launch_1(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    auto kernel = cuda_device_entry0;
    cudaLaunchConfig_t v5 = {0};
    v5.gridDim = (v4 - v3 + 63) / 64;
    v5.blockDim = 64;
    cudaError_t v6;
    v6 = cudaLaunchKernelEx(&v5, kernel, v0, v1, v2, v3, v4);
    printf("cuda_layer stage %u launch %s", v2, cudaGetErrorString(v6));
    putchar(10);
    printf("cuda_layer stage %u sync %s", v2, cudaGetErrorString(cudaDeviceSynchronize()));
    putchar(10);
    return ;
}
void run_layer_0(unsigned int v0){
    unsigned int * v1 = nullptr;
    FILE * f = fopen(getenv("MATVEC_BIN"), "rb"); if (f == NULL) exit(4); fseek(f, 0, SEEK_END);
    long n = ftell(f); fseek(f, 0, SEEK_SET); if (cudaMallocManaged(&v1, n)) exit(5);
    if (fread(v1, 1, n, f) < (size_t)n) exit(6); fclose(f);
    float * v2 = nullptr;
    if (cudaMallocManaged(&v2, v0 * sizeof(float))) exit(3);
    unsigned int v3;
    v3 = v1[0];
    unsigned int v4;
    v4 = v1[1];
    unsigned int v5;
    v5 = 0u;
    unsigned int v6;
    v6 = 0u;
    launch_1(v2, v1, v5, v6, v3);
    unsigned int v7;
    v7 = 1u;
    unsigned int v8;
    v8 = 2u * v3;
    launch_1(v2, v1, v7, v3, v8);
    unsigned int v9;
    v9 = 2u;
    unsigned int v10;
    v10 = v8 + v4;
    launch_1(v2, v1, v9, v8, v10);
    unsigned int v11;
    v11 = 3u;
    unsigned int v12;
    v12 = 3u * v3;
    unsigned int v13;
    v13 = v12 + v4;
    launch_1(v2, v1, v11, v10, v13);
    for (unsigned int i = 0; i < v0; i++) { int b; memcpy(&b, &v2[i], 4); printf("lane %u: %d", i, b); putchar(10); };
    cudaFree(v2); cudaFree(v1);
    return ;
}
void cuda_host_entry0() {
    unsigned int v0;
    v0 = 364u;
    return run_layer_0(v0);
}
