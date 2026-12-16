#include "cuda_forward_wp.hpp"
__device__ void put_5(float * v0, unsigned int v1, float v2){
    v0[v1] = v2;
    return ;
}
__device__ unsigned int word_8(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = v0[v1];
    return v2;
}
__device__ unsigned int dim_of_7(unsigned int * v0){
    unsigned int v1;
    v1 = 0u;
    return word_8(v0, v1);
}
__device__ unsigned int heads_of_10(unsigned int * v0){
    unsigned int v1;
    v1 = 3u;
    return word_8(v0, v1);
}
__device__ unsigned int kv_dim_of_9(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_7(v0);
    unsigned int v2;
    v2 = 4u;
    unsigned int v3;
    v3 = word_8(v0, v2);
    unsigned int v4;
    v4 = v1 * v3;
    unsigned int v5;
    v5 = heads_of_10(v0);
    unsigned int v6;
    v6 = v4 / v5;
    return v6;
}
__device__ unsigned int q_at_11(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_7(v0);
    unsigned int v2;
    v2 = 2u * v1;
    return v2;
}
__device__ unsigned int vocab_of_14(unsigned int * v0){
    unsigned int v1;
    v1 = 5u;
    return word_8(v0, v1);
}
__device__ unsigned int rms_base_13(unsigned int * v0){
    unsigned int v1;
    v1 = vocab_of_14(v0);
    unsigned int v2;
    v2 = dim_of_7(v0);
    unsigned int v3;
    v3 = v1 * v2;
    unsigned int v4;
    v4 = 7u + v3;
    return v4;
}
__device__ unsigned int layers_of_15(unsigned int * v0){
    unsigned int v1;
    v1 = 2u;
    return word_8(v0, v1);
}
__device__ unsigned int wq_base_12(unsigned int * v0){
    unsigned int v1;
    v1 = rms_base_13(v0);
    unsigned int v2;
    v2 = layers_of_15(v0);
    unsigned int v3;
    v3 = dim_of_7(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int wk_base_25(unsigned int * v0){
    unsigned int v1;
    v1 = wq_base_12(v0);
    unsigned int v2;
    v2 = layers_of_15(v0);
    unsigned int v3;
    v3 = dim_of_7(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = dim_of_7(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int wv_base_24(unsigned int * v0){
    unsigned int v1;
    v1 = wk_base_25(v0);
    unsigned int v2;
    v2 = layers_of_15(v0);
    unsigned int v3;
    v3 = dim_of_7(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_9(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int wo_base_23(unsigned int * v0){
    unsigned int v1;
    v1 = wv_base_24(v0);
    unsigned int v2;
    v2 = layers_of_15(v0);
    unsigned int v3;
    v3 = dim_of_7(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_9(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int ffn_rms_base_22(unsigned int * v0){
    unsigned int v1;
    v1 = wo_base_23(v0);
    unsigned int v2;
    v2 = layers_of_15(v0);
    unsigned int v3;
    v3 = dim_of_7(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = dim_of_7(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int w1_base_21(unsigned int * v0){
    unsigned int v1;
    v1 = ffn_rms_base_22(v0);
    unsigned int v2;
    v2 = layers_of_15(v0);
    unsigned int v3;
    v3 = dim_of_7(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int hidden_of_26(unsigned int * v0){
    unsigned int v1;
    v1 = 1u;
    return word_8(v0, v1);
}
__device__ unsigned int w2_base_20(unsigned int * v0){
    unsigned int v1;
    v1 = w1_base_21(v0);
    unsigned int v2;
    v2 = layers_of_15(v0);
    unsigned int v3;
    v3 = dim_of_7(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_26(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int w3_base_19(unsigned int * v0){
    unsigned int v1;
    v1 = w2_base_20(v0);
    unsigned int v2;
    v2 = layers_of_15(v0);
    unsigned int v3;
    v3 = dim_of_7(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_26(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int final_rms_base_18(unsigned int * v0){
    unsigned int v1;
    v1 = w3_base_19(v0);
    unsigned int v2;
    v2 = layers_of_15(v0);
    unsigned int v3;
    v3 = dim_of_7(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_26(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int seq_of_27(unsigned int * v0){
    unsigned int v1;
    v1 = 6u;
    return word_8(v0, v1);
}
__device__ unsigned int hs_of_28(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_7(v0);
    unsigned int v2;
    v2 = heads_of_10(v0);
    unsigned int v3;
    v3 = v1 / v2;
    return v3;
}
__device__ unsigned int rope_base_17(unsigned int * v0){
    unsigned int v1;
    v1 = final_rms_base_18(v0);
    unsigned int v2;
    v2 = dim_of_7(v0);
    unsigned int v3;
    v3 = v1 + v2;
    unsigned int v4;
    v4 = seq_of_27(v0);
    unsigned int v5;
    v5 = hs_of_28(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v3 + v6;
    return v7;
}
__device__ float weight_29(unsigned int * v0, unsigned int v1){
    float v2;
    v2 = __uint_as_float(v0[v1]);
    return v2;
}
__device__ unsigned int xb_at_30(unsigned int * v0){
    return dim_of_7(v0);
}
__device__ float cell_32(float * v0, unsigned int v1){
    float v2;
    v2 = v0[v1];
    return v2;
}
__device__ float dot_31(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7, float v8){
    while (1) {
        bool v9;
        v9 = v7 == v4;
        if (v9){
            return v8;
        } else {
            unsigned int v10;
            v10 = v3 * v4;
            unsigned int v11;
            v11 = v2 + v10;
            unsigned int v12;
            v12 = v11 + v7;
            float v13;
            v13 = weight_29(v0, v12);
            unsigned int v14;
            v14 = v6 + v7;
            float v15;
            v15 = cell_32(v1, v14);
            unsigned int v16;
            v16 = v7 + 1u;
            float v17;
            v17 = fmaf(v13, v15, v8);
            {
                unsigned int * tmp0 = v0;
                float * tmp1 = v1;
                unsigned int tmp2 = v2;
                unsigned int tmp3 = v3;
                unsigned int tmp4 = v4;
                unsigned int tmp5 = v5;
                unsigned int tmp6 = v6;
                unsigned int tmp7 = v16;
                float tmp8 = v17;
                v0 = tmp0;
                v1 = tmp1;
                v2 = tmp2;
                v3 = tmp3;
                v4 = tmp4;
                v5 = tmp5;
                v6 = tmp6;
                v7 = tmp7;
                v8 = tmp8;
            }
            continue;
        }
    }
}
__device__ float roped_16(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = v5 % 2u;
    unsigned int v7;
    v7 = v5 - v6;
    unsigned int v8;
    v8 = rope_base_17(v0);
    unsigned int v9;
    v9 = dim_of_7(v0);
    unsigned int v10;
    v10 = v4 * v9;
    unsigned int v11;
    v11 = v8 + v10;
    unsigned int v12;
    v12 = v11 + v7;
    float v13;
    v13 = weight_29(v0, v12);
    unsigned int v14;
    v14 = v12 + 1u;
    float v15;
    v15 = weight_29(v0, v14);
    unsigned int v16;
    v16 = dim_of_7(v0);
    unsigned int v17;
    v17 = xb_at_30(v0);
    unsigned int v18;
    v18 = 0u;
    float v19;
    v19 = 0.0f;
    float v20;
    v20 = dot_31(v0, v1, v2, v7, v16, v3, v17, v18, v19);
    unsigned int v21;
    v21 = v7 + 1u;
    unsigned int v22;
    v22 = dim_of_7(v0);
    unsigned int v23;
    v23 = xb_at_30(v0);
    unsigned int v24;
    v24 = 0u;
    float v25;
    v25 = 0.0f;
    float v26;
    v26 = dot_31(v0, v1, v2, v21, v22, v3, v23, v24, v25);
    bool v27;
    v27 = v5 == v7;
    if (v27){
        float v28;
        v28 = fmaf(v20, v13, -__fmul_rn(v26, v15));
        return v28;
    } else {
        float v29;
        v29 = fmaf(v20, v15, __fmul_rn(v26, v13));
        return v29;
    }
}
__device__ unsigned int logits_at_34(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_7(v0);
    unsigned int v2;
    v2 = 3u * v1;
    unsigned int v3;
    v3 = hidden_of_26(v0);
    unsigned int v4;
    v4 = v2 + v3;
    return v4;
}
__device__ unsigned int kc_at_33(unsigned int * v0){
    unsigned int v1;
    v1 = logits_at_34(v0);
    unsigned int v2;
    v2 = vocab_of_14(v0);
    unsigned int v3;
    v3 = v1 + v2;
    return v3;
}
__device__ unsigned int cache_row_35(unsigned int * v0, unsigned int v1, unsigned int v2){
    unsigned int v3;
    v3 = seq_of_27(v0);
    unsigned int v4;
    v4 = v1 * v3;
    unsigned int v5;
    v5 = v4 + v2;
    unsigned int v6;
    v6 = kv_dim_of_9(v0);
    unsigned int v7;
    v7 = v5 * v6;
    return v7;
}
__device__ unsigned int vc_at_36(unsigned int * v0){
    unsigned int v1;
    v1 = kc_at_33(v0);
    unsigned int v2;
    v2 = layers_of_15(v0);
    unsigned int v3;
    v3 = seq_of_27(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_9(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ void qkv_lane_6(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = dim_of_7(v0);
    unsigned int v6;
    v6 = kv_dim_of_9(v0);
    bool v7;
    v7 = v4 < v5;
    if (v7){
        unsigned int v8;
        v8 = q_at_11(v0);
        unsigned int v9;
        v9 = v8 + v4;
        unsigned int v10;
        v10 = wq_base_12(v0);
        unsigned int v11;
        v11 = v2 * v5;
        unsigned int v12;
        v12 = v11 * v5;
        unsigned int v13;
        v13 = v10 + v12;
        float v14;
        v14 = roped_16(v0, v1, v13, v5, v3, v4);
        return put_5(v1, v9, v14);
    } else {
        unsigned int v15;
        v15 = v5 + v6;
        bool v16;
        v16 = v4 < v15;
        if (v16){
            unsigned int v17;
            v17 = kc_at_33(v0);
            unsigned int v18;
            v18 = cache_row_35(v0, v2, v3);
            unsigned int v19;
            v19 = v17 + v18;
            unsigned int v20;
            v20 = v4 - v5;
            unsigned int v21;
            v21 = v19 + v20;
            unsigned int v22;
            v22 = wk_base_25(v0);
            unsigned int v23;
            v23 = v2 * v5;
            unsigned int v24;
            v24 = v23 * v6;
            unsigned int v25;
            v25 = v22 + v24;
            float v26;
            v26 = roped_16(v0, v1, v25, v6, v3, v20);
            return put_5(v1, v21, v26);
        } else {
            unsigned int v27;
            v27 = vc_at_36(v0);
            unsigned int v28;
            v28 = cache_row_35(v0, v2, v3);
            unsigned int v29;
            v29 = v27 + v28;
            unsigned int v30;
            v30 = v4 - v5;
            unsigned int v31;
            v31 = v30 - v6;
            unsigned int v32;
            v32 = v29 + v31;
            unsigned int v33;
            v33 = wv_base_24(v0);
            unsigned int v34;
            v34 = v2 * v5;
            unsigned int v35;
            v35 = v34 * v6;
            unsigned int v36;
            v36 = v33 + v35;
            unsigned int v37;
            v37 = xb_at_30(v0);
            unsigned int v38;
            v38 = 0u;
            float v39;
            v39 = 0.0f;
            float v40;
            v40 = dot_31(v0, v1, v36, v31, v5, v6, v37, v38, v39);
            return put_5(v1, v32, v40);
        }
    }
}
__device__ unsigned int kv_mul_of_38(unsigned int * v0){
    unsigned int v1;
    v1 = heads_of_10(v0);
    unsigned int v2;
    v2 = 4u;
    unsigned int v3;
    v3 = word_8(v0, v2);
    unsigned int v4;
    v4 = v1 / v3;
    return v4;
}
__device__ unsigned int toks_at_41(unsigned int * v0){
    unsigned int v1;
    v1 = vc_at_36(v0);
    unsigned int v2;
    v2 = layers_of_15(v0);
    unsigned int v3;
    v3 = seq_of_27(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_9(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int saved_at_40(unsigned int * v0){
    unsigned int v1;
    v1 = toks_at_41(v0);
    unsigned int v2;
    v2 = seq_of_27(v0);
    unsigned int v3;
    v3 = v1 + v2;
    return v3;
}
__device__ unsigned int att_at_39(unsigned int * v0){
    unsigned int v1;
    v1 = saved_at_40(v0);
    unsigned int v2;
    v2 = vocab_of_14(v0);
    unsigned int v3;
    v3 = v1 + v2;
    return v3;
}
__device__ float max_score_42(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        bool v7;
        v7 = v5 > v4;
        if (v7){
            return v6;
        } else {
            unsigned int v8;
            v8 = att_at_39(v0);
            unsigned int v9;
            v9 = seq_of_27(v0);
            unsigned int v10;
            v10 = v3 * v9;
            unsigned int v11;
            v11 = v8 + v10;
            unsigned int v12;
            v12 = v11 + v5;
            float v13;
            v13 = cell_32(v1, v12);
            unsigned int v14;
            v14 = v5 + 1u;
            bool v15;
            v15 = v13 > v6;
            float v16;
            if (v15){
                v16 = v13;
            } else {
                v16 = v6;
            }
            {
                unsigned int * tmp9 = v0;
                float * tmp10 = v1;
                unsigned int tmp11 = v2;
                unsigned int tmp12 = v3;
                unsigned int tmp13 = v4;
                unsigned int tmp14 = v14;
                float tmp15 = v16;
                v0 = tmp9;
                v1 = tmp10;
                v2 = tmp11;
                v3 = tmp12;
                v4 = tmp13;
                v5 = tmp14;
                v6 = tmp15;
            }
            continue;
        }
    }
}
__device__ float exp_sum_43(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, unsigned int v6, float v7){
    while (1) {
        bool v8;
        v8 = v6 > v4;
        if (v8){
            return v7;
        } else {
            unsigned int v9;
            v9 = att_at_39(v0);
            unsigned int v10;
            v10 = seq_of_27(v0);
            unsigned int v11;
            v11 = v3 * v10;
            unsigned int v12;
            v12 = v9 + v11;
            unsigned int v13;
            v13 = v12 + v6;
            float v14;
            v14 = cell_32(v1, v13);
            float v15;
            v15 = expf(v14 - v5);
            unsigned int v16;
            v16 = v6 + 1u;
            float v17;
            v17 = v7 + v15;
            {
                unsigned int * tmp16 = v0;
                float * tmp17 = v1;
                unsigned int tmp18 = v2;
                unsigned int tmp19 = v3;
                unsigned int tmp20 = v4;
                float tmp21 = v5;
                unsigned int tmp22 = v16;
                float tmp23 = v17;
                v0 = tmp16;
                v1 = tmp17;
                v2 = tmp18;
                v3 = tmp19;
                v4 = tmp20;
                v5 = tmp21;
                v6 = tmp22;
                v7 = tmp23;
            }
            continue;
        }
    }
}
__device__ float mix_44(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, float v6, unsigned int v7, unsigned int v8, float v9){
    while (1) {
        bool v10;
        v10 = v8 > v4;
        if (v10){
            return v9;
        } else {
            unsigned int v11;
            v11 = att_at_39(v0);
            unsigned int v12;
            v12 = seq_of_27(v0);
            unsigned int v13;
            v13 = v3 * v12;
            unsigned int v14;
            v14 = v11 + v13;
            unsigned int v15;
            v15 = v14 + v8;
            float v16;
            v16 = cell_32(v1, v15);
            float v17;
            v17 = expf(v16 - v5);
            float v18;
            v18 = v17 / v6;
            unsigned int v19;
            v19 = vc_at_36(v0);
            unsigned int v20;
            v20 = cache_row_35(v0, v2, v8);
            unsigned int v21;
            v21 = v19 + v20;
            unsigned int v22;
            v22 = v21 + v7;
            float v23;
            v23 = cell_32(v1, v22);
            unsigned int v24;
            v24 = v8 + 1u;
            float v25;
            v25 = fmaf(v18, v23, v9);
            {
                unsigned int * tmp24 = v0;
                float * tmp25 = v1;
                unsigned int tmp26 = v2;
                unsigned int tmp27 = v3;
                unsigned int tmp28 = v4;
                float tmp29 = v5;
                float tmp30 = v6;
                unsigned int tmp31 = v7;
                unsigned int tmp32 = v24;
                float tmp33 = v25;
                v0 = tmp24;
                v1 = tmp25;
                v2 = tmp26;
                v3 = tmp27;
                v4 = tmp28;
                v5 = tmp29;
                v6 = tmp30;
                v7 = tmp31;
                v8 = tmp32;
                v9 = tmp33;
            }
            continue;
        }
    }
}
__device__ void attn_lane_37(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = hs_of_28(v0);
    unsigned int v6;
    v6 = v4 / v5;
    unsigned int v7;
    v7 = kv_mul_of_38(v0);
    unsigned int v8;
    v8 = v6 / v7;
    unsigned int v9;
    v9 = v8 * v5;
    unsigned int v10;
    v10 = v4 % v5;
    unsigned int v11;
    v11 = v9 + v10;
    unsigned int v12;
    v12 = 1u;
    unsigned int v13;
    v13 = att_at_39(v0);
    unsigned int v14;
    v14 = seq_of_27(v0);
    unsigned int v15;
    v15 = v6 * v14;
    unsigned int v16;
    v16 = v13 + v15;
    float v17;
    v17 = cell_32(v1, v16);
    float v18;
    v18 = max_score_42(v0, v1, v2, v6, v3, v12, v17);
    unsigned int v19;
    v19 = 0u;
    float v20;
    v20 = 0.0f;
    float v21;
    v21 = exp_sum_43(v0, v1, v2, v6, v3, v18, v19, v20);
    unsigned int v22;
    v22 = xb_at_30(v0);
    unsigned int v23;
    v23 = v22 + v4;
    unsigned int v24;
    v24 = 0u;
    float v25;
    v25 = 0.0f;
    float v26;
    v26 = mix_44(v0, v1, v2, v6, v3, v18, v21, v11, v24, v25);
    return put_5(v1, v23, v26);
}
__device__ float dot_warp_46(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7){
    while (1) {
        bool v8;
        v8 = v6 >= v4;
        if (v8){
            return v7;
        } else {
            unsigned int v9;
            v9 = v3 * v4;
            unsigned int v10;
            v10 = v2 + v9;
            unsigned int v11;
            v11 = v10 + v6;
            float v12;
            v12 = weight_29(v0, v11);
            unsigned int v13;
            v13 = v5 + v6;
            float v14;
            v14 = cell_32(v1, v13);
            unsigned int v15;
            v15 = v6 + 32u;
            float v16;
            v16 = fmaf(v12, v14, v7);
            {
                unsigned int * tmp34 = v0;
                float * tmp35 = v1;
                unsigned int tmp36 = v2;
                unsigned int tmp37 = v3;
                unsigned int tmp38 = v4;
                unsigned int tmp39 = v5;
                unsigned int tmp40 = v15;
                float tmp41 = v16;
                v0 = tmp34;
                v1 = tmp35;
                v2 = tmp36;
                v3 = tmp37;
                v4 = tmp38;
                v5 = tmp39;
                v6 = tmp40;
                v7 = tmp41;
            }
            continue;
        }
    }
}
__device__ float warp_sum_47(float v0){
    float v1;
    v1 = __shfl_down_sync(0xffffffffu, v0, 16);
    float v2;
    v2 = v0 + v1;
    float v3;
    v3 = __shfl_down_sync(0xffffffffu, v2, 8);
    float v4;
    v4 = v2 + v3;
    float v5;
    v5 = __shfl_down_sync(0xffffffffu, v4, 4);
    float v6;
    v6 = v4 + v5;
    float v7;
    v7 = __shfl_down_sync(0xffffffffu, v6, 2);
    float v8;
    v8 = v6 + v7;
    float v9;
    v9 = __shfl_down_sync(0xffffffffu, v8, 1);
    float v10;
    v10 = v8 + v9;
    return v10;
}
__device__ unsigned int x_at_48(){
    return 0u;
}
__device__ void warp_add_45(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = v5 / 32u;
    unsigned int v7;
    v7 = v5 % 32u;
    float v8;
    v8 = 0.0f;
    float v9;
    v9 = dot_warp_46(v0, v1, v2, v6, v3, v4, v7, v8);
    float v10;
    v10 = warp_sum_47(v9);
    bool v11;
    v11 = v7 == 0u;
    if (v11){
        unsigned int v12;
        v12 = x_at_48();
        unsigned int v13;
        v13 = v12 + v6;
        unsigned int v14;
        v14 = x_at_48();
        unsigned int v15;
        v15 = v14 + v6;
        float v16;
        v16 = cell_32(v1, v15);
        float v17;
        v17 = v16 + v10;
        return put_5(v1, v13, v17);
    } else {
        return ;
    }
}
__device__ unsigned int hb_at_50(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_7(v0);
    unsigned int v2;
    v2 = 3u * v1;
    return v2;
}
__device__ void ffn_warp_49(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = dim_of_7(v0);
    unsigned int v5;
    v5 = hidden_of_26(v0);
    unsigned int v6;
    v6 = v3 / 32u;
    unsigned int v7;
    v7 = v3 % 32u;
    unsigned int v8;
    v8 = w1_base_21(v0);
    unsigned int v9;
    v9 = v2 * v4;
    unsigned int v10;
    v10 = v9 * v5;
    unsigned int v11;
    v11 = v8 + v10;
    unsigned int v12;
    v12 = xb_at_30(v0);
    float v13;
    v13 = 0.0f;
    float v14;
    v14 = dot_warp_46(v0, v1, v11, v6, v4, v12, v7, v13);
    float v15;
    v15 = warp_sum_47(v14);
    unsigned int v16;
    v16 = w3_base_19(v0);
    unsigned int v17;
    v17 = v16 + v10;
    unsigned int v18;
    v18 = xb_at_30(v0);
    float v19;
    v19 = 0.0f;
    float v20;
    v20 = dot_warp_46(v0, v1, v17, v6, v4, v18, v7, v19);
    float v21;
    v21 = warp_sum_47(v20);
    float v22;
    v22 = -v15;
    float v23;
    v23 = expf(v22);
    float v24;
    v24 = __fadd_rn(1.0f, v23);
    float v25;
    v25 = 1.0f / v24;
    float v26;
    v26 = v15 * v25;
    bool v27;
    v27 = v7 == 0u;
    if (v27){
        unsigned int v28;
        v28 = hb_at_50(v0);
        unsigned int v29;
        v29 = v28 + v6;
        float v30;
        v30 = v26 * v21;
        return put_5(v1, v29, v30);
    } else {
        return ;
    }
}
__device__ void cls_warp_51(unsigned int * v0, float * v1, unsigned int v2){
    unsigned int v3;
    v3 = v2 / 32u;
    unsigned int v4;
    v4 = v2 % 32u;
    unsigned int v5;
    v5 = 7u;
    unsigned int v6;
    v6 = dim_of_7(v0);
    unsigned int v7;
    v7 = xb_at_30(v0);
    float v8;
    v8 = 0.0f;
    float v9;
    v9 = dot_warp_46(v0, v1, v5, v3, v6, v7, v4, v8);
    float v10;
    v10 = warp_sum_47(v9);
    bool v11;
    v11 = v4 == 0u;
    if (v11){
        unsigned int v12;
        v12 = logits_at_34(v0);
        unsigned int v13;
        v13 = v12 + v3;
        return put_5(v1, v13, v10);
    } else {
        return ;
    }
}
__device__ float sum_squares_53(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, float v4){
    while (1) {
        unsigned int v5;
        v5 = dim_of_7(v0);
        bool v6;
        v6 = v3 == v5;
        if (v6){
            return v4;
        } else {
            unsigned int v7;
            v7 = v2 + v3;
            float v8;
            v8 = cell_32(v1, v7);
            unsigned int v9;
            v9 = v3 + 1u;
            float v10;
            v10 = fmaf(v8, v8, v4);
            {
                unsigned int * tmp42 = v0;
                float * tmp43 = v1;
                unsigned int tmp44 = v2;
                unsigned int tmp45 = v9;
                float tmp46 = v10;
                v0 = tmp42;
                v1 = tmp43;
                v2 = tmp44;
                v3 = tmp45;
                v4 = tmp46;
            }
            continue;
        }
    }
}
__device__ float norm_row_52(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = dim_of_7(v0);
    unsigned int v5;
    v5 = x_at_48();
    unsigned int v6;
    v6 = 0u;
    float v7;
    v7 = 0.0f;
    float v8;
    v8 = sum_squares_53(v0, v1, v5, v6, v7);
    float v9;
    v9 = v8 / (float)v4;
    float v10;
    v10 = v9 + 1E-05f;
    float v11;
    v11 = 1.0f / sqrtf(v10);
    unsigned int v12;
    v12 = v2 + v3;
    float v13;
    v13 = weight_29(v0, v12);
    unsigned int v14;
    v14 = x_at_48();
    unsigned int v15;
    v15 = v14 + v3;
    float v16;
    v16 = cell_32(v1, v15);
    float v17;
    v17 = v11 * v16;
    float v18;
    v18 = v13 * v17;
    return v18;
}
__device__ unsigned int token_before_54(unsigned int * v0, float * v1, unsigned int v2){
    bool v3;
    v3 = v2 == 0u;
    if (v3){
        return 1u;
    } else {
        unsigned int v4;
        v4 = toks_at_41(v0);
        unsigned int v5;
        v5 = v4 + v2;
        unsigned int v6;
        v6 = v5 - 1u;
        float v7;
        v7 = cell_32(v1, v6);
        unsigned int v8;
        v8 = (unsigned int)v7;
        return v8;
    }
}
__device__ unsigned int chunk_rows_55(){
    return 180u;
}
__device__ unsigned int argmax_range_56(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    while (1) {
        bool v5;
        v5 = v2 >= v3;
        if (v5){
            return v4;
        } else {
            unsigned int v6;
            v6 = v2 + 1u;
            unsigned int v7;
            v7 = logits_at_34(v0);
            unsigned int v8;
            v8 = v7 + v2;
            float v9;
            v9 = cell_32(v1, v8);
            unsigned int v10;
            v10 = logits_at_34(v0);
            unsigned int v11;
            v11 = v10 + v4;
            float v12;
            v12 = cell_32(v1, v11);
            bool v13;
            v13 = v9 > v12;
            unsigned int v14;
            if (v13){
                v14 = v2;
            } else {
                v14 = v4;
            }
            {
                unsigned int * tmp47 = v0;
                float * tmp48 = v1;
                unsigned int tmp49 = v6;
                unsigned int tmp50 = v3;
                unsigned int tmp51 = v14;
                v0 = tmp47;
                v1 = tmp48;
                v2 = tmp49;
                v3 = tmp50;
                v4 = tmp51;
            }
            continue;
        }
    }
}
__device__ unsigned int am_at_57(unsigned int * v0){
    unsigned int v1;
    v1 = att_at_39(v0);
    unsigned int v2;
    v2 = 3u;
    unsigned int v3;
    v3 = word_8(v0, v2);
    unsigned int v4;
    v4 = seq_of_27(v0);
    unsigned int v5;
    v5 = v3 * v4;
    unsigned int v6;
    v6 = v1 + v5;
    return v6;
}
__device__ unsigned int chunk_count_59(unsigned int * v0){
    unsigned int v1;
    v1 = vocab_of_14(v0);
    unsigned int v2;
    v2 = chunk_rows_55();
    unsigned int v3;
    v3 = v1 + v2;
    unsigned int v4;
    v4 = v3 - 1u;
    unsigned int v5;
    v5 = chunk_rows_55();
    unsigned int v6;
    v6 = v4 / v5;
    return v6;
}
__device__ unsigned int reduce_chunks_58(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    while (1) {
        unsigned int v4;
        v4 = chunk_count_59(v0);
        bool v5;
        v5 = v2 >= v4;
        if (v5){
            return v3;
        } else {
            unsigned int v6;
            v6 = v2 + 1u;
            unsigned int v7;
            v7 = am_at_57(v0);
            unsigned int v8;
            v8 = 2u * v2;
            unsigned int v9;
            v9 = v7 + v8;
            float v10;
            v10 = cell_32(v1, v9);
            unsigned int v11;
            v11 = am_at_57(v0);
            unsigned int v12;
            v12 = 2u * v3;
            unsigned int v13;
            v13 = v11 + v12;
            float v14;
            v14 = cell_32(v1, v13);
            bool v15;
            v15 = v10 > v14;
            unsigned int v16;
            if (v15){
                v16 = v2;
            } else {
                v16 = v3;
            }
            {
                unsigned int * tmp52 = v0;
                float * tmp53 = v1;
                unsigned int tmp54 = v6;
                unsigned int tmp55 = v16;
                v0 = tmp52;
                v1 = tmp53;
                v2 = tmp54;
                v3 = tmp55;
            }
            continue;
        }
    }
}
__device__ float score_60(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        unsigned int v7;
        v7 = hs_of_28(v0);
        bool v8;
        v8 = v5 == v7;
        if (v8){
            float v9;
            v9 = (float)v7;
            float v10;
            v10 = sqrtf(v9);
            float v11;
            v11 = v6 / v10;
            return v11;
        } else {
            unsigned int v12;
            v12 = q_at_11(v0);
            unsigned int v13;
            v13 = v3 * v7;
            unsigned int v14;
            v14 = v12 + v13;
            unsigned int v15;
            v15 = v14 + v5;
            float v16;
            v16 = cell_32(v1, v15);
            unsigned int v17;
            v17 = kc_at_33(v0);
            unsigned int v18;
            v18 = cache_row_35(v0, v2, v4);
            unsigned int v19;
            v19 = v17 + v18;
            unsigned int v20;
            v20 = kv_mul_of_38(v0);
            unsigned int v21;
            v21 = v3 / v20;
            unsigned int v22;
            v22 = v21 * v7;
            unsigned int v23;
            v23 = v19 + v22;
            unsigned int v24;
            v24 = v23 + v5;
            float v25;
            v25 = cell_32(v1, v24);
            unsigned int v26;
            v26 = v5 + 1u;
            float v27;
            v27 = fmaf(v16, v25, v6);
            {
                unsigned int * tmp56 = v0;
                float * tmp57 = v1;
                unsigned int tmp58 = v2;
                unsigned int tmp59 = v3;
                unsigned int tmp60 = v4;
                unsigned int tmp61 = v26;
                float tmp62 = v27;
                v0 = tmp56;
                v1 = tmp57;
                v2 = tmp58;
                v3 = tmp59;
                v4 = tmp60;
                v5 = tmp61;
                v6 = tmp62;
            }
            continue;
        }
    }
}
__device__ void stage_lane_4(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = dim_of_7(v0);
    unsigned int v7;
    v7 = hidden_of_26(v0);
    bool v8;
    v8 = v2 == 0u;
    if (v8){
        unsigned int v9;
        v9 = xb_at_30(v0);
        unsigned int v10;
        v10 = v9 + v5;
        unsigned int v11;
        v11 = rms_base_13(v0);
        unsigned int v12;
        v12 = v3 * v6;
        unsigned int v13;
        v13 = v11 + v12;
        float v14;
        v14 = norm_row_52(v0, v1, v13, v5);
        return put_5(v1, v10, v14);
    } else {
        bool v15;
        v15 = v2 == 1u;
        if (v15){
            return qkv_lane_6(v0, v1, v3, v4, v5);
        } else {
            bool v16;
            v16 = v2 == 2u;
            if (v16){
                return attn_lane_37(v0, v1, v3, v4, v5);
            } else {
                bool v17;
                v17 = v2 == 3u;
                if (v17){
                    unsigned int v18;
                    v18 = wo_base_23(v0);
                    unsigned int v19;
                    v19 = v3 * v6;
                    unsigned int v20;
                    v20 = v19 * v6;
                    unsigned int v21;
                    v21 = v18 + v20;
                    unsigned int v22;
                    v22 = xb_at_30(v0);
                    return warp_add_45(v0, v1, v21, v6, v22, v5);
                } else {
                    bool v23;
                    v23 = v2 == 4u;
                    if (v23){
                        unsigned int v24;
                        v24 = xb_at_30(v0);
                        unsigned int v25;
                        v25 = v24 + v5;
                        unsigned int v26;
                        v26 = ffn_rms_base_22(v0);
                        unsigned int v27;
                        v27 = v3 * v6;
                        unsigned int v28;
                        v28 = v26 + v27;
                        float v29;
                        v29 = norm_row_52(v0, v1, v28, v5);
                        return put_5(v1, v25, v29);
                    } else {
                        bool v30;
                        v30 = v2 == 5u;
                        if (v30){
                            return ffn_warp_49(v0, v1, v3, v5);
                        } else {
                            bool v31;
                            v31 = v2 == 6u;
                            if (v31){
                                unsigned int v32;
                                v32 = w2_base_20(v0);
                                unsigned int v33;
                                v33 = v3 * v6;
                                unsigned int v34;
                                v34 = v33 * v7;
                                unsigned int v35;
                                v35 = v32 + v34;
                                unsigned int v36;
                                v36 = hb_at_50(v0);
                                return warp_add_45(v0, v1, v35, v7, v36, v5);
                            } else {
                                bool v37;
                                v37 = v2 == 7u;
                                if (v37){
                                    unsigned int v38;
                                    v38 = xb_at_30(v0);
                                    unsigned int v39;
                                    v39 = v38 + v5;
                                    unsigned int v40;
                                    v40 = final_rms_base_18(v0);
                                    float v41;
                                    v41 = norm_row_52(v0, v1, v40, v5);
                                    return put_5(v1, v39, v41);
                                } else {
                                    bool v42;
                                    v42 = v2 == 8u;
                                    if (v42){
                                        return cls_warp_51(v0, v1, v5);
                                    } else {
                                        bool v43;
                                        v43 = v2 == 9u;
                                        if (v43){
                                            unsigned int v44;
                                            v44 = x_at_48();
                                            unsigned int v45;
                                            v45 = v44 + v5;
                                            unsigned int v46;
                                            v46 = token_before_54(v0, v1, v4);
                                            unsigned int v47;
                                            v47 = v46 * v6;
                                            unsigned int v48;
                                            v48 = 7u + v47;
                                            unsigned int v49;
                                            v49 = v48 + v5;
                                            float v50;
                                            v50 = weight_29(v0, v49);
                                            return put_5(v1, v45, v50);
                                        } else {
                                            bool v51;
                                            v51 = v2 == 10u;
                                            if (v51){
                                                unsigned int v52;
                                                v52 = chunk_rows_55();
                                                unsigned int v53;
                                                v53 = v5 * v52;
                                                unsigned int v54;
                                                v54 = chunk_rows_55();
                                                unsigned int v55;
                                                v55 = v53 + v54;
                                                unsigned int v56;
                                                v56 = vocab_of_14(v0);
                                                bool v57;
                                                v57 = v55 < v56;
                                                unsigned int v59;
                                                if (v57){
                                                    v59 = v55;
                                                } else {
                                                    v59 = vocab_of_14(v0);
                                                }
                                                unsigned int v60;
                                                v60 = v53 + 1u;
                                                unsigned int v61;
                                                v61 = argmax_range_56(v0, v1, v60, v59, v53);
                                                unsigned int v62;
                                                v62 = am_at_57(v0);
                                                unsigned int v63;
                                                v63 = 2u * v5;
                                                unsigned int v64;
                                                v64 = v62 + v63;
                                                unsigned int v65;
                                                v65 = logits_at_34(v0);
                                                unsigned int v66;
                                                v66 = v65 + v61;
                                                float v67;
                                                v67 = cell_32(v1, v66);
                                                put_5(v1, v64, v67);
                                                unsigned int v68;
                                                v68 = am_at_57(v0);
                                                unsigned int v69;
                                                v69 = v68 + v63;
                                                unsigned int v70;
                                                v70 = v69 + 1u;
                                                float v71;
                                                v71 = (float)v61;
                                                return put_5(v1, v70, v71);
                                            } else {
                                                bool v72;
                                                v72 = v2 == 11u;
                                                if (v72){
                                                    unsigned int v73;
                                                    v73 = saved_at_40(v0);
                                                    unsigned int v74;
                                                    v74 = v73 + v5;
                                                    unsigned int v75;
                                                    v75 = logits_at_34(v0);
                                                    unsigned int v76;
                                                    v76 = v75 + v5;
                                                    float v77;
                                                    v77 = cell_32(v1, v76);
                                                    return put_5(v1, v74, v77);
                                                } else {
                                                    bool v78;
                                                    v78 = v2 == 13u;
                                                    if (v78){
                                                        unsigned int v79;
                                                        v79 = 1u;
                                                        unsigned int v80;
                                                        v80 = 0u;
                                                        unsigned int v81;
                                                        v81 = reduce_chunks_58(v0, v1, v79, v80);
                                                        unsigned int v82;
                                                        v82 = toks_at_41(v0);
                                                        unsigned int v83;
                                                        v83 = v82 + v4;
                                                        unsigned int v84;
                                                        v84 = am_at_57(v0);
                                                        unsigned int v85;
                                                        v85 = 2u * v81;
                                                        unsigned int v86;
                                                        v86 = v84 + v85;
                                                        unsigned int v87;
                                                        v87 = v86 + 1u;
                                                        float v88;
                                                        v88 = cell_32(v1, v87);
                                                        return put_5(v1, v83, v88);
                                                    } else {
                                                        unsigned int v89;
                                                        v89 = v4 + 1u;
                                                        unsigned int v90;
                                                        v90 = v5 / v89;
                                                        unsigned int v91;
                                                        v91 = v5 % v89;
                                                        unsigned int v92;
                                                        v92 = att_at_39(v0);
                                                        unsigned int v93;
                                                        v93 = seq_of_27(v0);
                                                        unsigned int v94;
                                                        v94 = v90 * v93;
                                                        unsigned int v95;
                                                        v95 = v92 + v94;
                                                        unsigned int v96;
                                                        v96 = v95 + v91;
                                                        unsigned int v97;
                                                        v97 = 0u;
                                                        float v98;
                                                        v98 = 0.0f;
                                                        float v99;
                                                        v99 = score_60(v0, v1, v3, v90, v91, v97, v98);
                                                        return put_5(v1, v96, v99);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
__device__ void lane_body_3(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = threadIdx.x + blockIdx.x * blockDim.x;
    bool v7;
    v7 = v6 < v5;
    if (v7){
        return stage_lane_4(v1, v0, v2, v3, v4, v6);
    } else {
        return ;
    }
}
extern "C" __global__ void cuda_device_entry0(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5) {
    spiral_arena_enter();
    return lane_body_3(v0, v1, v2, v3, v4, v5);
}
void launch_2(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    auto kernel = cuda_device_entry0;
    cudaLaunchConfig_t v6 = {0};
    v6.gridDim = (v5 + 63) / 64;
    v6.blockDim = 64;
    cudaError_t v7;
    v7 = cudaLaunchKernelEx(&v6, kernel, v0, v1, v2, v3, v4, v5);
    if (v7) { printf("cuda_forward launch %s", cudaGetErrorString(v7)); putchar(10); exit(7); };
    return ;
}
void layer_loop_61(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7){
    while (1) {
        bool v8;
        v8 = v5 == v6;
        if (v8){
            return ;
        } else {
            unsigned int v9;
            v9 = 0u;
            launch_2(v0, v1, v9, v5, v7, v2);
            unsigned int v10;
            v10 = 1u;
            unsigned int v11;
            v11 = 2u * v4;
            unsigned int v12;
            v12 = v2 + v11;
            launch_2(v0, v1, v10, v5, v7, v12);
            unsigned int v13;
            v13 = v1[3];
            unsigned int v14;
            v14 = 12u;
            unsigned int v15;
            v15 = v7 + 1u;
            unsigned int v16;
            v16 = v13 * v15;
            launch_2(v0, v1, v14, v5, v7, v16);
            unsigned int v17;
            v17 = 2u;
            launch_2(v0, v1, v17, v5, v7, v2);
            unsigned int v18;
            v18 = 3u;
            unsigned int v19;
            v19 = v2 * 32u;
            launch_2(v0, v1, v18, v5, v7, v19);
            unsigned int v20;
            v20 = 4u;
            launch_2(v0, v1, v20, v5, v7, v2);
            unsigned int v21;
            v21 = 5u;
            unsigned int v22;
            v22 = v3 * 32u;
            launch_2(v0, v1, v21, v5, v7, v22);
            unsigned int v23;
            v23 = 6u;
            launch_2(v0, v1, v23, v5, v7, v19);
            unsigned int v24;
            v24 = v5 + 1u;
            {
                float * tmp63 = v0;
                unsigned int * tmp64 = v1;
                unsigned int tmp65 = v2;
                unsigned int tmp66 = v3;
                unsigned int tmp67 = v4;
                unsigned int tmp68 = v24;
                unsigned int tmp69 = v6;
                unsigned int tmp70 = v7;
                v0 = tmp63;
                v1 = tmp64;
                v2 = tmp65;
                v3 = tmp66;
                v4 = tmp67;
                v5 = tmp68;
                v6 = tmp69;
                v7 = tmp70;
            }
            continue;
        }
    }
}
void pos_loop_1(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    while (1) {
        bool v5;
        v5 = v2 == v3;
        if (v5){
            return ;
        } else {
            unsigned int v6;
            v6 = v1[0];
            unsigned int v7;
            v7 = v1[1];
            unsigned int v8;
            v8 = v1[2];
            unsigned int v9;
            v9 = v1[5];
            unsigned int v10;
            v10 = v1[0] * v1[4] / v1[3];
            unsigned int v11;
            v11 = 9u;
            unsigned int v12;
            v12 = 0u;
            launch_2(v0, v1, v11, v12, v2, v6);
            unsigned int v13;
            v13 = 0u;
            layer_loop_61(v0, v1, v6, v7, v10, v13, v8, v2);
            unsigned int v14;
            v14 = 7u;
            unsigned int v15;
            v15 = 0u;
            launch_2(v0, v1, v14, v15, v2, v6);
            unsigned int v16;
            v16 = 8u;
            unsigned int v17;
            v17 = 0u;
            unsigned int v18;
            v18 = v9 * 32u;
            launch_2(v0, v1, v16, v17, v2, v18);
            bool v19;
            v19 = v2 == 0u;
            if (v19){
                unsigned int v20;
                v20 = 11u;
                unsigned int v21;
                v21 = 0u;
                launch_2(v0, v1, v20, v21, v2, v9);
            } else {
            }
            unsigned int v22;
            v22 = 10u;
            unsigned int v23;
            v23 = 0u;
            unsigned int v24;
            v24 = v9 + 179u;
            unsigned int v25;
            v25 = v24 / 180u;
            launch_2(v0, v1, v22, v23, v2, v25);
            unsigned int v26;
            v26 = 13u;
            unsigned int v27;
            v27 = 0u;
            unsigned int v28;
            v28 = 1u;
            launch_2(v0, v1, v26, v27, v2, v28);
            unsigned int v29;
            v29 = v2 + 1u;
            {
                float * tmp71 = v0;
                unsigned int * tmp72 = v1;
                unsigned int tmp73 = v29;
                unsigned int tmp74 = v3;
                unsigned int tmp75 = v4;
                v0 = tmp71;
                v1 = tmp72;
                v2 = tmp73;
                v3 = tmp74;
                v4 = tmp75;
            }
            continue;
        }
    }
}
void dump_saved_from_62(float * v0, unsigned int v1, unsigned int v2, unsigned int v3){
    while (1) {
        bool v4;
        v4 = v3 >= v2;
        if (v4){
            return ;
        } else {
            int v5 = 0;
            unsigned int v6;
            v6 = v1 + v3;
            memcpy(&v5, &v0[v6], 4);
            printf("lane %u: %d", v3, v5);
            putchar(10);
            unsigned int v7;
            v7 = v3 + 1u;
            {
                float * tmp76 = v0;
                unsigned int tmp77 = v1;
                unsigned int tmp78 = v2;
                unsigned int tmp79 = v7;
                v0 = tmp76;
                v1 = tmp77;
                v2 = tmp78;
                v3 = tmp79;
            }
            continue;
        }
    }
}
void dump_tokens_from_63(float * v0, unsigned int v1, unsigned int v2, unsigned int v3){
    while (1) {
        bool v4;
        v4 = v3 >= v2;
        if (v4){
            return ;
        } else {
            unsigned int v5;
            v5 = v1 + v3;
            float v6;
            v6 = v0[v5];
            unsigned int v7;
            v7 = (unsigned int)v6;
            printf("tok %u %u", v3, v7);
            putchar(10);
            unsigned int v8;
            v8 = v3 + 1u;
            {
                float * tmp80 = v0;
                unsigned int tmp81 = v1;
                unsigned int tmp82 = v2;
                unsigned int tmp83 = v8;
                v0 = tmp80;
                v1 = tmp81;
                v2 = tmp82;
                v3 = tmp83;
            }
            continue;
        }
    }
}
void run_forward_0(unsigned int v0){
    unsigned int * v1 = nullptr;
    long v2 = 0;
    FILE * f = fopen(getenv("MATVEC_BIN"), "rb"); if (f == NULL) exit(4); fseek(f, 0, SEEK_END);
    long n = ftell(f); fseek(f, 0, SEEK_SET); if (cudaMallocManaged(&v1, n)) exit(5);
    if (fread(v1, 1, n, f) < (size_t)n) exit(6); fclose(f); v2 = n;
    unsigned int v3;
    v3 = v1[0u];
    unsigned int v4;
    v4 = 3u * v3;
    unsigned int v5;
    v5 = v1[1u];
    unsigned int v6;
    v6 = v4 + v5;
    unsigned int v7;
    v7 = v1[5u];
    unsigned int v8;
    v8 = v6 + v7;
    unsigned int v9;
    v9 = v1[2u];
    unsigned int v10;
    v10 = 2u * v9;
    unsigned int v11;
    v11 = v1[6u];
    unsigned int v12;
    v12 = v10 * v11;
    unsigned int v13;
    v13 = v1[0u];
    unsigned int v14;
    v14 = v1[4u];
    unsigned int v15;
    v15 = v13 * v14;
    unsigned int v16;
    v16 = v1[3u];
    unsigned int v17;
    v17 = v15 / v16;
    unsigned int v18;
    v18 = v12 * v17;
    unsigned int v19;
    v19 = v8 + v18;
    float * v20 = nullptr;
    unsigned int v21;
    v21 = v1[6u];
    unsigned int v22;
    v22 = v19 + v21;
    unsigned int v23;
    v23 = v1[5u];
    unsigned int v24;
    v24 = v22 + v23;
    unsigned int v25;
    v25 = v1[3u];
    unsigned int v26;
    v26 = v1[6u];
    unsigned int v27;
    v27 = v25 * v26;
    unsigned int v28;
    v28 = v24 + v27;
    unsigned int v29;
    v29 = v1[5u];
    unsigned int v30;
    v30 = v29 / 180u;
    unsigned int v31;
    v31 = v30 + 1u;
    unsigned int v32;
    v32 = 2u * v31;
    unsigned int v33;
    v33 = v28 + v32;
    unsigned long long v34;
    v34 = (unsigned long long)v33;
    unsigned long long v35;
    v35 = v34 * 4ull;
    cudaError_t v36;
    v36 = cudaMallocManaged(&v20, v35);
    int v37;
    v37 = v36;
    bool v38;
    v38 = v37 != 0;
    if (v38){
        exit(3);
    } else {
    }
    memset(v20, 0, v35);
    int v39 = 0;
    cudaGetDevice(&v39);
    cudaMemLocation v40;
    v40 = cudaMemLocation{cudaMemLocationTypeDevice, v39};
    cudaMemPrefetchAsync(v1, v2, v40, 0);
    unsigned long long v41;
    v41 = (unsigned long long)v19;
    unsigned long long v42;
    v42 = v41 * 4ull;
    cudaMemPrefetchAsync(v20, v42, v40, 0);
    cudaDeviceSynchronize();
    cudaEvent_t v43;
    cudaEvent_t v44;
    cudaEventCreate(&v43); cudaEventCreate(&v44); cudaEventRecord(v43, 0);
    unsigned int v45;
    v45 = 0u;
    unsigned int v46;
    v46 = 1u;
    pos_loop_1(v20, v1, v45, v0, v46);
    float v47;
    v47 = [&]{ float ms = 0; cudaEventRecord(v44, 0); cudaEventSynchronize(v44); cudaEventElapsedTime(&ms, v43, v44); return ms; }();
    printf("decode_ms %.3f tokens %u tok_per_s %.2f", v47, v0, v0 * 1000.0f / v47); putchar(10);
    cudaError_t v48;
    v48 = cudaDeviceSynchronize();
    int v49;
    v49 = v48;
    bool v50;
    v50 = v49 != 0;
    if (v50){
        const char * v51;
        v51 = cudaGetErrorString(v48);
        printf("cuda_forward sync %s", v51);
        putchar(10);
        exit(8);
    } else {
    }
    unsigned int v52;
    v52 = v1[6u];
    unsigned int v53;
    v53 = v19 + v52;
    unsigned int v54;
    v54 = v1[5u];
    unsigned int v55;
    v55 = 0u;
    dump_saved_from_62(v20, v53, v54, v55);
    unsigned int v56;
    v56 = 0u;
    dump_tokens_from_63(v20, v19, v0, v56);
    cudaFree(v20); cudaFree(v1);
    return ;
}
void cuda_host_entry0() {
    unsigned int v0;
    v0 = 20u;
    return run_forward_0(v0);
}
