#include "cuda_forward.hpp"
__device__ void put_6(float * v0, unsigned int v1, float v2){
    v0[v1] = v2;
    return ;
}
__device__ unsigned int word_9(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = v0[v1];
    return v2;
}
__device__ unsigned int dim_of_8(unsigned int * v0){
    unsigned int v1;
    v1 = 0u;
    return word_9(v0, v1);
}
__device__ unsigned int heads_of_11(unsigned int * v0){
    unsigned int v1;
    v1 = 3u;
    return word_9(v0, v1);
}
__device__ unsigned int kv_dim_of_10(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_8(v0);
    unsigned int v2;
    v2 = 4u;
    unsigned int v3;
    v3 = word_9(v0, v2);
    unsigned int v4;
    v4 = v1 * v3;
    unsigned int v5;
    v5 = heads_of_11(v0);
    unsigned int v6;
    v6 = v4 / v5;
    return v6;
}
__device__ unsigned int q_at_12(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_8(v0);
    unsigned int v2;
    v2 = 2u * v1;
    return v2;
}
__device__ unsigned int vocab_of_15(unsigned int * v0){
    unsigned int v1;
    v1 = 5u;
    return word_9(v0, v1);
}
__device__ unsigned int rms_base_14(unsigned int * v0){
    unsigned int v1;
    v1 = vocab_of_15(v0);
    unsigned int v2;
    v2 = dim_of_8(v0);
    unsigned int v3;
    v3 = v1 * v2;
    unsigned int v4;
    v4 = 7u + v3;
    return v4;
}
__device__ unsigned int layers_of_16(unsigned int * v0){
    unsigned int v1;
    v1 = 2u;
    return word_9(v0, v1);
}
__device__ unsigned int wq_base_13(unsigned int * v0){
    unsigned int v1;
    v1 = rms_base_14(v0);
    unsigned int v2;
    v2 = layers_of_16(v0);
    unsigned int v3;
    v3 = dim_of_8(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int wk_base_26(unsigned int * v0){
    unsigned int v1;
    v1 = wq_base_13(v0);
    unsigned int v2;
    v2 = layers_of_16(v0);
    unsigned int v3;
    v3 = dim_of_8(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = dim_of_8(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int wv_base_25(unsigned int * v0){
    unsigned int v1;
    v1 = wk_base_26(v0);
    unsigned int v2;
    v2 = layers_of_16(v0);
    unsigned int v3;
    v3 = dim_of_8(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_10(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int wo_base_24(unsigned int * v0){
    unsigned int v1;
    v1 = wv_base_25(v0);
    unsigned int v2;
    v2 = layers_of_16(v0);
    unsigned int v3;
    v3 = dim_of_8(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_10(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int ffn_rms_base_23(unsigned int * v0){
    unsigned int v1;
    v1 = wo_base_24(v0);
    unsigned int v2;
    v2 = layers_of_16(v0);
    unsigned int v3;
    v3 = dim_of_8(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = dim_of_8(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int w1_base_22(unsigned int * v0){
    unsigned int v1;
    v1 = ffn_rms_base_23(v0);
    unsigned int v2;
    v2 = layers_of_16(v0);
    unsigned int v3;
    v3 = dim_of_8(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int hidden_of_27(unsigned int * v0){
    unsigned int v1;
    v1 = 1u;
    return word_9(v0, v1);
}
__device__ unsigned int w2_base_21(unsigned int * v0){
    unsigned int v1;
    v1 = w1_base_22(v0);
    unsigned int v2;
    v2 = layers_of_16(v0);
    unsigned int v3;
    v3 = dim_of_8(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_27(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int w3_base_20(unsigned int * v0){
    unsigned int v1;
    v1 = w2_base_21(v0);
    unsigned int v2;
    v2 = layers_of_16(v0);
    unsigned int v3;
    v3 = dim_of_8(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_27(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int final_rms_base_19(unsigned int * v0){
    unsigned int v1;
    v1 = w3_base_20(v0);
    unsigned int v2;
    v2 = layers_of_16(v0);
    unsigned int v3;
    v3 = dim_of_8(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_27(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int seq_of_28(unsigned int * v0){
    unsigned int v1;
    v1 = 6u;
    return word_9(v0, v1);
}
__device__ unsigned int hs_of_29(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_8(v0);
    unsigned int v2;
    v2 = heads_of_11(v0);
    unsigned int v3;
    v3 = v1 / v2;
    return v3;
}
__device__ unsigned int rope_base_18(unsigned int * v0){
    unsigned int v1;
    v1 = final_rms_base_19(v0);
    unsigned int v2;
    v2 = dim_of_8(v0);
    unsigned int v3;
    v3 = v1 + v2;
    unsigned int v4;
    v4 = seq_of_28(v0);
    unsigned int v5;
    v5 = hs_of_29(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v3 + v6;
    return v7;
}
__device__ float weight_30(unsigned int * v0, unsigned int v1){
    float v2;
    v2 = __uint_as_float(v0[v1]);
    return v2;
}
__device__ unsigned int xb_at_31(unsigned int * v0){
    return dim_of_8(v0);
}
__device__ float cell_33(float * v0, unsigned int v1){
    float v2;
    v2 = v0[v1];
    return v2;
}
__device__ float dot_32(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7){
    while (1) {
        bool v8;
        v8 = v6 == v4;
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
            v12 = weight_30(v0, v11);
            unsigned int v13;
            v13 = v5 + v6;
            float v14;
            v14 = cell_33(v1, v13);
            unsigned int v15;
            v15 = v6 + 1u;
            float v16;
            v16 = fmaf(v12, v14, v7);
            {
                unsigned int * tmp0 = v0;
                float * tmp1 = v1;
                unsigned int tmp2 = v2;
                unsigned int tmp3 = v3;
                unsigned int tmp4 = v4;
                unsigned int tmp5 = v5;
                unsigned int tmp6 = v15;
                float tmp7 = v16;
                v0 = tmp0;
                v1 = tmp1;
                v2 = tmp2;
                v3 = tmp3;
                v4 = tmp4;
                v5 = tmp5;
                v6 = tmp6;
                v7 = tmp7;
            }
            continue;
        }
    }
}
__device__ float roped_17(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = v4 % 2u;
    unsigned int v6;
    v6 = v4 - v5;
    unsigned int v7;
    v7 = rope_base_18(v0);
    unsigned int v8;
    v8 = dim_of_8(v0);
    unsigned int v9;
    v9 = v3 * v8;
    unsigned int v10;
    v10 = v7 + v9;
    unsigned int v11;
    v11 = v10 + v6;
    float v12;
    v12 = weight_30(v0, v11);
    unsigned int v13;
    v13 = v11 + 1u;
    float v14;
    v14 = weight_30(v0, v13);
    unsigned int v15;
    v15 = dim_of_8(v0);
    unsigned int v16;
    v16 = xb_at_31(v0);
    unsigned int v17;
    v17 = 0u;
    float v18;
    v18 = 0.0f;
    float v19;
    v19 = dot_32(v0, v1, v2, v6, v15, v16, v17, v18);
    unsigned int v20;
    v20 = v6 + 1u;
    unsigned int v21;
    v21 = dim_of_8(v0);
    unsigned int v22;
    v22 = xb_at_31(v0);
    unsigned int v23;
    v23 = 0u;
    float v24;
    v24 = 0.0f;
    float v25;
    v25 = dot_32(v0, v1, v2, v20, v21, v22, v23, v24);
    bool v26;
    v26 = v4 == v6;
    if (v26){
        float v27;
        v27 = fmaf(v19, v12, -__fmul_rn(v25, v14));
        return v27;
    } else {
        float v28;
        v28 = fmaf(v19, v14, __fmul_rn(v25, v12));
        return v28;
    }
}
__device__ unsigned int logits_at_35(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_8(v0);
    unsigned int v2;
    v2 = 3u * v1;
    unsigned int v3;
    v3 = hidden_of_27(v0);
    unsigned int v4;
    v4 = v2 + v3;
    return v4;
}
__device__ unsigned int kc_at_34(unsigned int * v0){
    unsigned int v1;
    v1 = logits_at_35(v0);
    unsigned int v2;
    v2 = vocab_of_15(v0);
    unsigned int v3;
    v3 = v1 + v2;
    return v3;
}
__device__ unsigned int cache_row_36(unsigned int * v0, unsigned int v1, unsigned int v2){
    unsigned int v3;
    v3 = seq_of_28(v0);
    unsigned int v4;
    v4 = v1 * v3;
    unsigned int v5;
    v5 = v4 + v2;
    unsigned int v6;
    v6 = kv_dim_of_10(v0);
    unsigned int v7;
    v7 = v5 * v6;
    return v7;
}
__device__ unsigned int vc_at_37(unsigned int * v0){
    unsigned int v1;
    v1 = kc_at_34(v0);
    unsigned int v2;
    v2 = layers_of_16(v0);
    unsigned int v3;
    v3 = seq_of_28(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_10(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ void qkv_lane_7(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = dim_of_8(v0);
    unsigned int v6;
    v6 = kv_dim_of_10(v0);
    bool v7;
    v7 = v4 < v5;
    if (v7){
        unsigned int v8;
        v8 = q_at_12(v0);
        unsigned int v9;
        v9 = v8 + v4;
        unsigned int v10;
        v10 = wq_base_13(v0);
        unsigned int v11;
        v11 = v2 * v5;
        unsigned int v12;
        v12 = v11 * v5;
        unsigned int v13;
        v13 = v10 + v12;
        float v14;
        v14 = roped_17(v0, v1, v13, v3, v4);
        return put_6(v1, v9, v14);
    } else {
        unsigned int v15;
        v15 = v5 + v6;
        bool v16;
        v16 = v4 < v15;
        if (v16){
            unsigned int v17;
            v17 = kc_at_34(v0);
            unsigned int v18;
            v18 = cache_row_36(v0, v2, v3);
            unsigned int v19;
            v19 = v17 + v18;
            unsigned int v20;
            v20 = v4 - v5;
            unsigned int v21;
            v21 = v19 + v20;
            unsigned int v22;
            v22 = wk_base_26(v0);
            unsigned int v23;
            v23 = v2 * v5;
            unsigned int v24;
            v24 = v23 * v6;
            unsigned int v25;
            v25 = v22 + v24;
            float v26;
            v26 = roped_17(v0, v1, v25, v3, v20);
            return put_6(v1, v21, v26);
        } else {
            unsigned int v27;
            v27 = vc_at_37(v0);
            unsigned int v28;
            v28 = cache_row_36(v0, v2, v3);
            unsigned int v29;
            v29 = v27 + v28;
            unsigned int v30;
            v30 = v4 - v5;
            unsigned int v31;
            v31 = v30 - v6;
            unsigned int v32;
            v32 = v29 + v31;
            unsigned int v33;
            v33 = wv_base_25(v0);
            unsigned int v34;
            v34 = v2 * v5;
            unsigned int v35;
            v35 = v34 * v6;
            unsigned int v36;
            v36 = v33 + v35;
            unsigned int v37;
            v37 = xb_at_31(v0);
            unsigned int v38;
            v38 = 0u;
            float v39;
            v39 = 0.0f;
            float v40;
            v40 = dot_32(v0, v1, v36, v31, v5, v37, v38, v39);
            return put_6(v1, v32, v40);
        }
    }
}
__device__ unsigned int kv_mul_of_39(unsigned int * v0){
    unsigned int v1;
    v1 = heads_of_11(v0);
    unsigned int v2;
    v2 = 4u;
    unsigned int v3;
    v3 = word_9(v0, v2);
    unsigned int v4;
    v4 = v1 / v3;
    return v4;
}
__device__ float score_40(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        unsigned int v7;
        v7 = hs_of_29(v0);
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
            v12 = q_at_12(v0);
            unsigned int v13;
            v13 = v3 * v7;
            unsigned int v14;
            v14 = v12 + v13;
            unsigned int v15;
            v15 = v14 + v5;
            float v16;
            v16 = cell_33(v1, v15);
            unsigned int v17;
            v17 = kc_at_34(v0);
            unsigned int v18;
            v18 = cache_row_36(v0, v2, v4);
            unsigned int v19;
            v19 = v17 + v18;
            unsigned int v20;
            v20 = kv_mul_of_39(v0);
            unsigned int v21;
            v21 = v3 / v20;
            unsigned int v22;
            v22 = v21 * v7;
            unsigned int v23;
            v23 = v19 + v22;
            unsigned int v24;
            v24 = v23 + v5;
            float v25;
            v25 = cell_33(v1, v24);
            unsigned int v26;
            v26 = v5 + 1u;
            float v27;
            v27 = fmaf(v16, v25, v6);
            {
                unsigned int * tmp8 = v0;
                float * tmp9 = v1;
                unsigned int tmp10 = v2;
                unsigned int tmp11 = v3;
                unsigned int tmp12 = v4;
                unsigned int tmp13 = v26;
                float tmp14 = v27;
                v0 = tmp8;
                v1 = tmp9;
                v2 = tmp10;
                v3 = tmp11;
                v4 = tmp12;
                v5 = tmp13;
                v6 = tmp14;
            }
            continue;
        }
    }
}
__device__ float max_score_41(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        bool v7;
        v7 = v5 > v4;
        if (v7){
            return v6;
        } else {
            unsigned int v8;
            v8 = 0u;
            float v9;
            v9 = 0.0f;
            float v10;
            v10 = score_40(v0, v1, v2, v3, v5, v8, v9);
            unsigned int v11;
            v11 = v5 + 1u;
            bool v12;
            v12 = v10 > v6;
            float v13;
            if (v12){
                v13 = v10;
            } else {
                v13 = v6;
            }
            {
                unsigned int * tmp15 = v0;
                float * tmp16 = v1;
                unsigned int tmp17 = v2;
                unsigned int tmp18 = v3;
                unsigned int tmp19 = v4;
                unsigned int tmp20 = v11;
                float tmp21 = v13;
                v0 = tmp15;
                v1 = tmp16;
                v2 = tmp17;
                v3 = tmp18;
                v4 = tmp19;
                v5 = tmp20;
                v6 = tmp21;
            }
            continue;
        }
    }
}
__device__ float exp_sum_42(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, unsigned int v6, float v7){
    while (1) {
        bool v8;
        v8 = v6 > v4;
        if (v8){
            return v7;
        } else {
            unsigned int v9;
            v9 = 0u;
            float v10;
            v10 = 0.0f;
            float v11;
            v11 = score_40(v0, v1, v2, v3, v6, v9, v10);
            float v12;
            v12 = expf(v11 - v5);
            unsigned int v13;
            v13 = v6 + 1u;
            float v14;
            v14 = v7 + v12;
            {
                unsigned int * tmp22 = v0;
                float * tmp23 = v1;
                unsigned int tmp24 = v2;
                unsigned int tmp25 = v3;
                unsigned int tmp26 = v4;
                float tmp27 = v5;
                unsigned int tmp28 = v13;
                float tmp29 = v14;
                v0 = tmp22;
                v1 = tmp23;
                v2 = tmp24;
                v3 = tmp25;
                v4 = tmp26;
                v5 = tmp27;
                v6 = tmp28;
                v7 = tmp29;
            }
            continue;
        }
    }
}
__device__ float mix_43(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, float v6, unsigned int v7, unsigned int v8, float v9){
    while (1) {
        bool v10;
        v10 = v8 > v4;
        if (v10){
            return v9;
        } else {
            unsigned int v11;
            v11 = 0u;
            float v12;
            v12 = 0.0f;
            float v13;
            v13 = score_40(v0, v1, v2, v3, v8, v11, v12);
            float v14;
            v14 = expf(v13 - v5);
            float v15;
            v15 = v14 / v6;
            unsigned int v16;
            v16 = vc_at_37(v0);
            unsigned int v17;
            v17 = cache_row_36(v0, v2, v8);
            unsigned int v18;
            v18 = v16 + v17;
            unsigned int v19;
            v19 = v18 + v7;
            float v20;
            v20 = cell_33(v1, v19);
            unsigned int v21;
            v21 = v8 + 1u;
            float v22;
            v22 = fmaf(v15, v20, v9);
            {
                unsigned int * tmp30 = v0;
                float * tmp31 = v1;
                unsigned int tmp32 = v2;
                unsigned int tmp33 = v3;
                unsigned int tmp34 = v4;
                float tmp35 = v5;
                float tmp36 = v6;
                unsigned int tmp37 = v7;
                unsigned int tmp38 = v21;
                float tmp39 = v22;
                v0 = tmp30;
                v1 = tmp31;
                v2 = tmp32;
                v3 = tmp33;
                v4 = tmp34;
                v5 = tmp35;
                v6 = tmp36;
                v7 = tmp37;
                v8 = tmp38;
                v9 = tmp39;
            }
            continue;
        }
    }
}
__device__ void attn_lane_38(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = hs_of_29(v0);
    unsigned int v6;
    v6 = v4 / v5;
    unsigned int v7;
    v7 = kv_mul_of_39(v0);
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
    v13 = 0u;
    unsigned int v14;
    v14 = 0u;
    float v15;
    v15 = 0.0f;
    float v16;
    v16 = score_40(v0, v1, v2, v6, v13, v14, v15);
    float v17;
    v17 = max_score_41(v0, v1, v2, v6, v3, v12, v16);
    unsigned int v18;
    v18 = 0u;
    float v19;
    v19 = 0.0f;
    float v20;
    v20 = exp_sum_42(v0, v1, v2, v6, v3, v17, v18, v19);
    unsigned int v21;
    v21 = xb_at_31(v0);
    unsigned int v22;
    v22 = v21 + v4;
    unsigned int v23;
    v23 = 0u;
    float v24;
    v24 = 0.0f;
    float v25;
    v25 = mix_43(v0, v1, v2, v6, v3, v17, v20, v11, v23, v24);
    return put_6(v1, v22, v25);
}
__device__ unsigned int hb_at_45(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_8(v0);
    unsigned int v2;
    v2 = 3u * v1;
    return v2;
}
__device__ void ffn_lane_44(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = dim_of_8(v0);
    unsigned int v5;
    v5 = hidden_of_27(v0);
    unsigned int v6;
    v6 = w1_base_22(v0);
    unsigned int v7;
    v7 = v2 * v4;
    unsigned int v8;
    v8 = v7 * v5;
    unsigned int v9;
    v9 = v6 + v8;
    unsigned int v10;
    v10 = xb_at_31(v0);
    unsigned int v11;
    v11 = 0u;
    float v12;
    v12 = 0.0f;
    float v13;
    v13 = dot_32(v0, v1, v9, v3, v4, v10, v11, v12);
    unsigned int v14;
    v14 = w3_base_20(v0);
    unsigned int v15;
    v15 = v14 + v8;
    unsigned int v16;
    v16 = xb_at_31(v0);
    unsigned int v17;
    v17 = 0u;
    float v18;
    v18 = 0.0f;
    float v19;
    v19 = dot_32(v0, v1, v15, v3, v4, v16, v17, v18);
    float v20;
    v20 = -v13;
    float v21;
    v21 = expf(v20);
    float v22;
    v22 = __fadd_rn(1.0f, v21);
    float v23;
    v23 = 1.0f / v22;
    float v24;
    v24 = v13 * v23;
    unsigned int v25;
    v25 = hb_at_45(v0);
    unsigned int v26;
    v26 = v25 + v3;
    float v27;
    v27 = v24 * v19;
    return put_6(v1, v26, v27);
}
__device__ unsigned int x_at_47(){
    return 0u;
}
__device__ float sum_squares_48(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, float v4){
    while (1) {
        unsigned int v5;
        v5 = dim_of_8(v0);
        bool v6;
        v6 = v3 == v5;
        if (v6){
            return v4;
        } else {
            unsigned int v7;
            v7 = v2 + v3;
            float v8;
            v8 = cell_33(v1, v7);
            unsigned int v9;
            v9 = v3 + 1u;
            float v10;
            v10 = fmaf(v8, v8, v4);
            {
                unsigned int * tmp40 = v0;
                float * tmp41 = v1;
                unsigned int tmp42 = v2;
                unsigned int tmp43 = v9;
                float tmp44 = v10;
                v0 = tmp40;
                v1 = tmp41;
                v2 = tmp42;
                v3 = tmp43;
                v4 = tmp44;
            }
            continue;
        }
    }
}
__device__ float norm_row_46(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = dim_of_8(v0);
    unsigned int v5;
    v5 = x_at_47();
    unsigned int v6;
    v6 = 0u;
    float v7;
    v7 = 0.0f;
    float v8;
    v8 = sum_squares_48(v0, v1, v5, v6, v7);
    float v9;
    v9 = v8 / (float)v4;
    float v10;
    v10 = v9 + 1E-05f;
    float v11;
    v11 = 1.0f / sqrtf(v10);
    unsigned int v12;
    v12 = v2 + v3;
    float v13;
    v13 = weight_30(v0, v12);
    unsigned int v14;
    v14 = x_at_47();
    unsigned int v15;
    v15 = v14 + v3;
    float v16;
    v16 = cell_33(v1, v15);
    float v17;
    v17 = v11 * v16;
    float v18;
    v18 = v13 * v17;
    return v18;
}
__device__ void stage_lane_5(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = dim_of_8(v0);
    unsigned int v7;
    v7 = hidden_of_27(v0);
    bool v8;
    v8 = v2 == 0u;
    if (v8){
        unsigned int v9;
        v9 = xb_at_31(v0);
        unsigned int v10;
        v10 = v9 + v5;
        unsigned int v11;
        v11 = rms_base_14(v0);
        unsigned int v12;
        v12 = v3 * v6;
        unsigned int v13;
        v13 = v11 + v12;
        float v14;
        v14 = norm_row_46(v0, v1, v13, v5);
        return put_6(v1, v10, v14);
    } else {
        bool v15;
        v15 = v2 == 1u;
        if (v15){
            return qkv_lane_7(v0, v1, v3, v4, v5);
        } else {
            bool v16;
            v16 = v2 == 2u;
            if (v16){
                return attn_lane_38(v0, v1, v3, v4, v5);
            } else {
                bool v17;
                v17 = v2 == 3u;
                if (v17){
                    unsigned int v18;
                    v18 = x_at_47();
                    unsigned int v19;
                    v19 = v18 + v5;
                    unsigned int v20;
                    v20 = x_at_47();
                    unsigned int v21;
                    v21 = v20 + v5;
                    float v22;
                    v22 = cell_33(v1, v21);
                    unsigned int v23;
                    v23 = wo_base_24(v0);
                    unsigned int v24;
                    v24 = v3 * v6;
                    unsigned int v25;
                    v25 = v24 * v6;
                    unsigned int v26;
                    v26 = v23 + v25;
                    unsigned int v27;
                    v27 = xb_at_31(v0);
                    unsigned int v28;
                    v28 = 0u;
                    float v29;
                    v29 = 0.0f;
                    float v30;
                    v30 = dot_32(v0, v1, v26, v5, v6, v27, v28, v29);
                    float v31;
                    v31 = v22 + v30;
                    return put_6(v1, v19, v31);
                } else {
                    bool v32;
                    v32 = v2 == 4u;
                    if (v32){
                        unsigned int v33;
                        v33 = xb_at_31(v0);
                        unsigned int v34;
                        v34 = v33 + v5;
                        unsigned int v35;
                        v35 = ffn_rms_base_23(v0);
                        unsigned int v36;
                        v36 = v3 * v6;
                        unsigned int v37;
                        v37 = v35 + v36;
                        float v38;
                        v38 = norm_row_46(v0, v1, v37, v5);
                        return put_6(v1, v34, v38);
                    } else {
                        bool v39;
                        v39 = v2 == 5u;
                        if (v39){
                            return ffn_lane_44(v0, v1, v3, v5);
                        } else {
                            bool v40;
                            v40 = v2 == 6u;
                            if (v40){
                                unsigned int v41;
                                v41 = x_at_47();
                                unsigned int v42;
                                v42 = v41 + v5;
                                unsigned int v43;
                                v43 = x_at_47();
                                unsigned int v44;
                                v44 = v43 + v5;
                                float v45;
                                v45 = cell_33(v1, v44);
                                unsigned int v46;
                                v46 = w2_base_21(v0);
                                unsigned int v47;
                                v47 = v3 * v6;
                                unsigned int v48;
                                v48 = v47 * v7;
                                unsigned int v49;
                                v49 = v46 + v48;
                                unsigned int v50;
                                v50 = hb_at_45(v0);
                                unsigned int v51;
                                v51 = 0u;
                                float v52;
                                v52 = 0.0f;
                                float v53;
                                v53 = dot_32(v0, v1, v49, v5, v7, v50, v51, v52);
                                float v54;
                                v54 = v45 + v53;
                                return put_6(v1, v42, v54);
                            } else {
                                bool v55;
                                v55 = v2 == 7u;
                                if (v55){
                                    unsigned int v56;
                                    v56 = xb_at_31(v0);
                                    unsigned int v57;
                                    v57 = v56 + v5;
                                    unsigned int v58;
                                    v58 = final_rms_base_19(v0);
                                    float v59;
                                    v59 = norm_row_46(v0, v1, v58, v5);
                                    return put_6(v1, v57, v59);
                                } else {
                                    unsigned int v60;
                                    v60 = logits_at_35(v0);
                                    unsigned int v61;
                                    v61 = v60 + v5;
                                    unsigned int v62;
                                    v62 = 7u;
                                    unsigned int v63;
                                    v63 = xb_at_31(v0);
                                    unsigned int v64;
                                    v64 = 0u;
                                    float v65;
                                    v65 = 0.0f;
                                    float v66;
                                    v66 = dot_32(v0, v1, v62, v5, v6, v63, v64, v65);
                                    return put_6(v1, v61, v66);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
__device__ void lane_body_4(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = threadIdx.x + blockIdx.x * blockDim.x;
    bool v7;
    v7 = v6 < v5;
    if (v7){
        return stage_lane_5(v1, v0, v2, v3, v4, v6);
    } else {
        return ;
    }
}
extern "C" __global__ void cuda_device_entry0(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5) {
    spiral_arena_enter();
    return lane_body_4(v0, v1, v2, v3, v4, v5);
}
void launch_3(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    auto kernel = cuda_device_entry0;
    cudaLaunchConfig_t v6 = {0};
    v6.gridDim = (v5 + 63) / 64;
    v6.blockDim = 64;
    cudaError_t v7;
    v7 = cudaLaunchKernelEx(&v6, kernel, v0, v1, v2, v3, v4, v5);
    if (v7) { printf("cuda_forward launch %s", cudaGetErrorString(v7)); putchar(10); exit(7); };
    cudaError_t v8;
    v8 = cudaDeviceSynchronize();
    int v9;
    v9 = v8;
    bool v10;
    v10 = v9 != 0;
    if (v10){
        const char * v11;
        v11 = cudaGetErrorString(v8);
        printf("cuda_forward sync %s", v11);
        putchar(10);
        exit(8);
        return ;
    } else {
        return ;
    }
}
void layer_loop_2(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7){
    while (1) {
        bool v8;
        v8 = v5 == v6;
        if (v8){
            return ;
        } else {
            unsigned int v9;
            v9 = 0u;
            launch_3(v0, v1, v9, v5, v7, v2);
            unsigned int v10;
            v10 = 1u;
            unsigned int v11;
            v11 = 2u * v4;
            unsigned int v12;
            v12 = v2 + v11;
            launch_3(v0, v1, v10, v5, v7, v12);
            unsigned int v13;
            v13 = 2u;
            launch_3(v0, v1, v13, v5, v7, v2);
            unsigned int v14;
            v14 = 3u;
            launch_3(v0, v1, v14, v5, v7, v2);
            unsigned int v15;
            v15 = 4u;
            launch_3(v0, v1, v15, v5, v7, v2);
            unsigned int v16;
            v16 = 5u;
            launch_3(v0, v1, v16, v5, v7, v3);
            unsigned int v17;
            v17 = 6u;
            launch_3(v0, v1, v17, v5, v7, v2);
            unsigned int v18;
            v18 = v5 + 1u;
            {
                float * tmp45 = v0;
                unsigned int * tmp46 = v1;
                unsigned int tmp47 = v2;
                unsigned int tmp48 = v3;
                unsigned int tmp49 = v4;
                unsigned int tmp50 = v18;
                unsigned int tmp51 = v6;
                unsigned int tmp52 = v7;
                v0 = tmp45;
                v1 = tmp46;
                v2 = tmp47;
                v3 = tmp48;
                v4 = tmp49;
                v5 = tmp50;
                v6 = tmp51;
                v7 = tmp52;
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
            v11 = 3u * v6;
            unsigned int v12;
            v12 = v11 + v7;
            memcpy(&v0[0], &v1[7 + v4 * v6], v6 * 4);
            unsigned int v13;
            v13 = 0u;
            layer_loop_2(v0, v1, v6, v7, v10, v13, v8, v2);
            unsigned int v14;
            v14 = 7u;
            unsigned int v15;
            v15 = 0u;
            launch_3(v0, v1, v14, v15, v2, v6);
            unsigned int v16;
            v16 = 8u;
            unsigned int v17;
            v17 = 0u;
            launch_3(v0, v1, v16, v17, v2, v9);
            if (v2 == 0) for (unsigned int i = 0; i < v9; i++) { int b; memcpy(&b, &v0[v12 + i], 4); printf("lane %u: %d", i, b); putchar(10); };
            unsigned int v18;
            v18 = [&]{ unsigned int b = 0; for (unsigned int i = 1; i < v9; i++) if (v0[v12 + i] > v0[v12 + b]) b = i; return b; }();
            printf("tok %u %u", v2, v18); putchar(10);
            unsigned int v19;
            v19 = v2 + 1u;
            {
                float * tmp53 = v0;
                unsigned int * tmp54 = v1;
                unsigned int tmp55 = v19;
                unsigned int tmp56 = v3;
                unsigned int tmp57 = v18;
                v0 = tmp53;
                v1 = tmp54;
                v2 = tmp55;
                v3 = tmp56;
                v4 = tmp57;
            }
            continue;
        }
    }
}
void run_forward_0(unsigned int v0){
    unsigned int * v1 = nullptr;
    FILE * f = fopen(getenv("MATVEC_BIN"), "rb"); if (f == NULL) exit(4); fseek(f, 0, SEEK_END);
    long n = ftell(f); fseek(f, 0, SEEK_SET); if (cudaMallocManaged(&v1, n)) exit(5);
    if (fread(v1, 1, n, f) < (size_t)n) exit(6); fclose(f);
    unsigned int v2;
    v2 = v1[0u];
    unsigned int v3;
    v3 = 3u * v2;
    unsigned int v4;
    v4 = v1[1u];
    unsigned int v5;
    v5 = v3 + v4;
    unsigned int v6;
    v6 = v1[5u];
    unsigned int v7;
    v7 = v5 + v6;
    unsigned int v8;
    v8 = v1[2u];
    unsigned int v9;
    v9 = 2u * v8;
    unsigned int v10;
    v10 = v1[6u];
    unsigned int v11;
    v11 = v9 * v10;
    unsigned int v12;
    v12 = v1[0u];
    unsigned int v13;
    v13 = v1[4u];
    unsigned int v14;
    v14 = v12 * v13;
    unsigned int v15;
    v15 = v1[3u];
    unsigned int v16;
    v16 = v14 / v15;
    unsigned int v17;
    v17 = v11 * v16;
    unsigned int v18;
    v18 = v7 + v17;
    float * v19 = nullptr;
    if (cudaMallocManaged(&v19, v18 * sizeof(float))) exit(3); memset(v19, 0, v18 * sizeof(float));
    unsigned int v20;
    v20 = 0u;
    unsigned int v21;
    v21 = 1u;
    pos_loop_1(v19, v1, v20, v0, v21);
    cudaFree(v19); cudaFree(v1);
    return ;
}
void cuda_host_entry0() {
    unsigned int v0;
    v0 = 20u;
    return run_forward_0(v0);
}
