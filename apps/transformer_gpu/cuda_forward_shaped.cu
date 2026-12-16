#include "cuda_forward_shaped.hpp"
__device__ void put_13(float * v0, unsigned int v1, float v2){
    v0[v1] = v2;
    return ;
}
__device__ unsigned int dim_of_15(unsigned int * v0){
    return 288u;
}
__device__ unsigned int kv_heads_of_17(unsigned int * v0){
    return 6u;
}
__device__ unsigned int heads_of_18(unsigned int * v0){
    return 6u;
}
__device__ unsigned int kv_dim_of_16(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_15(v0);
    unsigned int v2;
    v2 = kv_heads_of_17(v0);
    unsigned int v3;
    v3 = v1 * v2;
    unsigned int v4;
    v4 = heads_of_18(v0);
    unsigned int v5;
    v5 = v3 / v4;
    return v5;
}
__device__ unsigned int q_at_19(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_15(v0);
    unsigned int v2;
    v2 = 2u * v1;
    return v2;
}
__device__ unsigned int vocab_of_22(unsigned int * v0){
    return 32000u;
}
__device__ unsigned int rms_base_21(unsigned int * v0){
    unsigned int v1;
    v1 = vocab_of_22(v0);
    unsigned int v2;
    v2 = dim_of_15(v0);
    unsigned int v3;
    v3 = v1 * v2;
    unsigned int v4;
    v4 = 7u + v3;
    return v4;
}
__device__ unsigned int layers_of_23(unsigned int * v0){
    return 6u;
}
__device__ unsigned int wq_base_20(unsigned int * v0){
    unsigned int v1;
    v1 = rms_base_21(v0);
    unsigned int v2;
    v2 = layers_of_23(v0);
    unsigned int v3;
    v3 = dim_of_15(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int wk_base_33(unsigned int * v0){
    unsigned int v1;
    v1 = wq_base_20(v0);
    unsigned int v2;
    v2 = layers_of_23(v0);
    unsigned int v3;
    v3 = dim_of_15(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = dim_of_15(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int wv_base_32(unsigned int * v0){
    unsigned int v1;
    v1 = wk_base_33(v0);
    unsigned int v2;
    v2 = layers_of_23(v0);
    unsigned int v3;
    v3 = dim_of_15(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_16(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int wo_base_31(unsigned int * v0){
    unsigned int v1;
    v1 = wv_base_32(v0);
    unsigned int v2;
    v2 = layers_of_23(v0);
    unsigned int v3;
    v3 = dim_of_15(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_16(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int ffn_rms_base_30(unsigned int * v0){
    unsigned int v1;
    v1 = wo_base_31(v0);
    unsigned int v2;
    v2 = layers_of_23(v0);
    unsigned int v3;
    v3 = dim_of_15(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = dim_of_15(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int w1_base_29(unsigned int * v0){
    unsigned int v1;
    v1 = ffn_rms_base_30(v0);
    unsigned int v2;
    v2 = layers_of_23(v0);
    unsigned int v3;
    v3 = dim_of_15(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int hidden_of_34(unsigned int * v0){
    return 768u;
}
__device__ unsigned int w2_base_28(unsigned int * v0){
    unsigned int v1;
    v1 = w1_base_29(v0);
    unsigned int v2;
    v2 = layers_of_23(v0);
    unsigned int v3;
    v3 = dim_of_15(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_34(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int w3_base_27(unsigned int * v0){
    unsigned int v1;
    v1 = w2_base_28(v0);
    unsigned int v2;
    v2 = layers_of_23(v0);
    unsigned int v3;
    v3 = dim_of_15(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_34(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int final_rms_base_26(unsigned int * v0){
    unsigned int v1;
    v1 = w3_base_27(v0);
    unsigned int v2;
    v2 = layers_of_23(v0);
    unsigned int v3;
    v3 = dim_of_15(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_34(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int seq_of_35(unsigned int * v0){
    return 256u;
}
__device__ unsigned int hs_of_36(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_15(v0);
    unsigned int v2;
    v2 = heads_of_18(v0);
    unsigned int v3;
    v3 = v1 / v2;
    return v3;
}
__device__ unsigned int rope_base_25(unsigned int * v0){
    unsigned int v1;
    v1 = final_rms_base_26(v0);
    unsigned int v2;
    v2 = dim_of_15(v0);
    unsigned int v3;
    v3 = v1 + v2;
    unsigned int v4;
    v4 = seq_of_35(v0);
    unsigned int v5;
    v5 = hs_of_36(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v3 + v6;
    return v7;
}
__device__ float weight_37(unsigned int * v0, unsigned int v1){
    float v2;
    v2 = __uint_as_float(v0[v1]);
    return v2;
}
__device__ unsigned int xb_at_38(unsigned int * v0){
    return dim_of_15(v0);
}
__device__ float cell_40(float * v0, unsigned int v1){
    float v2;
    v2 = v0[v1];
    return v2;
}
__device__ float dot_39(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7, float v8){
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
            v13 = weight_37(v0, v12);
            unsigned int v14;
            v14 = v6 + v7;
            float v15;
            v15 = cell_40(v1, v14);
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
__device__ float roped_24(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = v5 % 2u;
    unsigned int v7;
    v7 = v5 - v6;
    unsigned int v8;
    v8 = rope_base_25(v0);
    unsigned int v9;
    v9 = dim_of_15(v0);
    unsigned int v10;
    v10 = v4 * v9;
    unsigned int v11;
    v11 = v8 + v10;
    unsigned int v12;
    v12 = v11 + v7;
    float v13;
    v13 = weight_37(v0, v12);
    unsigned int v14;
    v14 = v12 + 1u;
    float v15;
    v15 = weight_37(v0, v14);
    unsigned int v16;
    v16 = dim_of_15(v0);
    unsigned int v17;
    v17 = xb_at_38(v0);
    unsigned int v18;
    v18 = 0u;
    float v19;
    v19 = 0.0f;
    float v20;
    v20 = dot_39(v0, v1, v2, v7, v16, v3, v17, v18, v19);
    unsigned int v21;
    v21 = v7 + 1u;
    unsigned int v22;
    v22 = dim_of_15(v0);
    unsigned int v23;
    v23 = xb_at_38(v0);
    unsigned int v24;
    v24 = 0u;
    float v25;
    v25 = 0.0f;
    float v26;
    v26 = dot_39(v0, v1, v2, v21, v22, v3, v23, v24, v25);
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
__device__ unsigned int logits_at_42(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_15(v0);
    unsigned int v2;
    v2 = 3u * v1;
    unsigned int v3;
    v3 = hidden_of_34(v0);
    unsigned int v4;
    v4 = v2 + v3;
    return v4;
}
__device__ unsigned int kc_at_41(unsigned int * v0){
    unsigned int v1;
    v1 = logits_at_42(v0);
    unsigned int v2;
    v2 = vocab_of_22(v0);
    unsigned int v3;
    v3 = v1 + v2;
    return v3;
}
__device__ unsigned int cache_row_43(unsigned int * v0, unsigned int v1, unsigned int v2){
    unsigned int v3;
    v3 = seq_of_35(v0);
    unsigned int v4;
    v4 = v1 * v3;
    unsigned int v5;
    v5 = v4 + v2;
    unsigned int v6;
    v6 = kv_dim_of_16(v0);
    unsigned int v7;
    v7 = v5 * v6;
    return v7;
}
__device__ unsigned int vc_at_44(unsigned int * v0){
    unsigned int v1;
    v1 = kc_at_41(v0);
    unsigned int v2;
    v2 = layers_of_23(v0);
    unsigned int v3;
    v3 = seq_of_35(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_16(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ void qkv_lane_14(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = dim_of_15(v0);
    unsigned int v6;
    v6 = kv_dim_of_16(v0);
    bool v7;
    v7 = v4 < v5;
    if (v7){
        unsigned int v8;
        v8 = q_at_19(v0);
        unsigned int v9;
        v9 = v8 + v4;
        unsigned int v10;
        v10 = wq_base_20(v0);
        unsigned int v11;
        v11 = v2 * v5;
        unsigned int v12;
        v12 = v11 * v5;
        unsigned int v13;
        v13 = v10 + v12;
        float v14;
        v14 = roped_24(v0, v1, v13, v5, v3, v4);
        return put_13(v1, v9, v14);
    } else {
        unsigned int v15;
        v15 = v5 + v6;
        bool v16;
        v16 = v4 < v15;
        if (v16){
            unsigned int v17;
            v17 = kc_at_41(v0);
            unsigned int v18;
            v18 = cache_row_43(v0, v2, v3);
            unsigned int v19;
            v19 = v17 + v18;
            unsigned int v20;
            v20 = v4 - v5;
            unsigned int v21;
            v21 = v19 + v20;
            unsigned int v22;
            v22 = wk_base_33(v0);
            unsigned int v23;
            v23 = v2 * v5;
            unsigned int v24;
            v24 = v23 * v6;
            unsigned int v25;
            v25 = v22 + v24;
            float v26;
            v26 = roped_24(v0, v1, v25, v6, v3, v20);
            return put_13(v1, v21, v26);
        } else {
            unsigned int v27;
            v27 = vc_at_44(v0);
            unsigned int v28;
            v28 = cache_row_43(v0, v2, v3);
            unsigned int v29;
            v29 = v27 + v28;
            unsigned int v30;
            v30 = v4 - v5;
            unsigned int v31;
            v31 = v30 - v6;
            unsigned int v32;
            v32 = v29 + v31;
            unsigned int v33;
            v33 = wv_base_32(v0);
            unsigned int v34;
            v34 = v2 * v5;
            unsigned int v35;
            v35 = v34 * v6;
            unsigned int v36;
            v36 = v33 + v35;
            unsigned int v37;
            v37 = xb_at_38(v0);
            unsigned int v38;
            v38 = 0u;
            float v39;
            v39 = 0.0f;
            float v40;
            v40 = dot_39(v0, v1, v36, v31, v5, v6, v37, v38, v39);
            return put_13(v1, v32, v40);
        }
    }
}
__device__ unsigned int kv_mul_of_46(unsigned int * v0){
    unsigned int v1;
    v1 = heads_of_18(v0);
    unsigned int v2;
    v2 = kv_heads_of_17(v0);
    unsigned int v3;
    v3 = v1 / v2;
    return v3;
}
__device__ unsigned int toks_at_49(unsigned int * v0){
    unsigned int v1;
    v1 = vc_at_44(v0);
    unsigned int v2;
    v2 = layers_of_23(v0);
    unsigned int v3;
    v3 = seq_of_35(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_16(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int saved_at_48(unsigned int * v0){
    unsigned int v1;
    v1 = toks_at_49(v0);
    unsigned int v2;
    v2 = seq_of_35(v0);
    unsigned int v3;
    v3 = v1 + v2;
    return v3;
}
__device__ unsigned int att_at_47(unsigned int * v0){
    unsigned int v1;
    v1 = saved_at_48(v0);
    unsigned int v2;
    v2 = vocab_of_22(v0);
    unsigned int v3;
    v3 = v1 + v2;
    return v3;
}
__device__ float max_score_50(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        bool v7;
        v7 = v5 > v4;
        if (v7){
            return v6;
        } else {
            unsigned int v8;
            v8 = att_at_47(v0);
            unsigned int v9;
            v9 = seq_of_35(v0);
            unsigned int v10;
            v10 = v3 * v9;
            unsigned int v11;
            v11 = v8 + v10;
            unsigned int v12;
            v12 = v11 + v5;
            float v13;
            v13 = cell_40(v1, v12);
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
__device__ float exp_sum_51(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, unsigned int v6, float v7){
    while (1) {
        bool v8;
        v8 = v6 > v4;
        if (v8){
            return v7;
        } else {
            unsigned int v9;
            v9 = att_at_47(v0);
            unsigned int v10;
            v10 = seq_of_35(v0);
            unsigned int v11;
            v11 = v3 * v10;
            unsigned int v12;
            v12 = v9 + v11;
            unsigned int v13;
            v13 = v12 + v6;
            float v14;
            v14 = cell_40(v1, v13);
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
__device__ float mix_52(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, float v6, unsigned int v7, unsigned int v8, float v9){
    while (1) {
        bool v10;
        v10 = v8 > v4;
        if (v10){
            return v9;
        } else {
            unsigned int v11;
            v11 = att_at_47(v0);
            unsigned int v12;
            v12 = seq_of_35(v0);
            unsigned int v13;
            v13 = v3 * v12;
            unsigned int v14;
            v14 = v11 + v13;
            unsigned int v15;
            v15 = v14 + v8;
            float v16;
            v16 = cell_40(v1, v15);
            float v17;
            v17 = expf(v16 - v5);
            float v18;
            v18 = v17 / v6;
            unsigned int v19;
            v19 = vc_at_44(v0);
            unsigned int v20;
            v20 = cache_row_43(v0, v2, v8);
            unsigned int v21;
            v21 = v19 + v20;
            unsigned int v22;
            v22 = v21 + v7;
            float v23;
            v23 = cell_40(v1, v22);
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
__device__ void attn_lane_45(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = hs_of_36(v0);
    unsigned int v6;
    v6 = v4 / v5;
    unsigned int v7;
    v7 = kv_mul_of_46(v0);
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
    v13 = att_at_47(v0);
    unsigned int v14;
    v14 = seq_of_35(v0);
    unsigned int v15;
    v15 = v6 * v14;
    unsigned int v16;
    v16 = v13 + v15;
    float v17;
    v17 = cell_40(v1, v16);
    float v18;
    v18 = max_score_50(v0, v1, v2, v6, v3, v12, v17);
    unsigned int v19;
    v19 = 0u;
    float v20;
    v20 = 0.0f;
    float v21;
    v21 = exp_sum_51(v0, v1, v2, v6, v3, v18, v19, v20);
    unsigned int v22;
    v22 = xb_at_38(v0);
    unsigned int v23;
    v23 = v22 + v4;
    unsigned int v24;
    v24 = 0u;
    float v25;
    v25 = 0.0f;
    float v26;
    v26 = mix_52(v0, v1, v2, v6, v3, v18, v21, v11, v24, v25);
    return put_13(v1, v23, v26);
}
__device__ float dot_warp_54(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7){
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
            v12 = weight_37(v0, v11);
            unsigned int v13;
            v13 = v5 + v6;
            float v14;
            v14 = cell_40(v1, v13);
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
__device__ float warp_sum_55(float v0){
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
__device__ unsigned int x_at_56(){
    return 0u;
}
__device__ void warp_add_53(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = v5 / 32u;
    unsigned int v7;
    v7 = v5 % 32u;
    float v8;
    v8 = 0.0f;
    float v9;
    v9 = dot_warp_54(v0, v1, v2, v6, v3, v4, v7, v8);
    float v10;
    v10 = warp_sum_55(v9);
    bool v11;
    v11 = v7 == 0u;
    if (v11){
        unsigned int v12;
        v12 = x_at_56();
        unsigned int v13;
        v13 = v12 + v6;
        unsigned int v14;
        v14 = x_at_56();
        unsigned int v15;
        v15 = v14 + v6;
        float v16;
        v16 = cell_40(v1, v15);
        float v17;
        v17 = v16 + v10;
        return put_13(v1, v13, v17);
    } else {
        return ;
    }
}
__device__ unsigned int hb_at_58(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_15(v0);
    unsigned int v2;
    v2 = 3u * v1;
    return v2;
}
__device__ void ffn_warp_57(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = dim_of_15(v0);
    unsigned int v5;
    v5 = hidden_of_34(v0);
    unsigned int v6;
    v6 = v3 / 32u;
    unsigned int v7;
    v7 = v3 % 32u;
    unsigned int v8;
    v8 = w1_base_29(v0);
    unsigned int v9;
    v9 = v2 * v4;
    unsigned int v10;
    v10 = v9 * v5;
    unsigned int v11;
    v11 = v8 + v10;
    unsigned int v12;
    v12 = xb_at_38(v0);
    float v13;
    v13 = 0.0f;
    float v14;
    v14 = dot_warp_54(v0, v1, v11, v6, v4, v12, v7, v13);
    float v15;
    v15 = warp_sum_55(v14);
    unsigned int v16;
    v16 = w3_base_27(v0);
    unsigned int v17;
    v17 = v16 + v10;
    unsigned int v18;
    v18 = xb_at_38(v0);
    float v19;
    v19 = 0.0f;
    float v20;
    v20 = dot_warp_54(v0, v1, v17, v6, v4, v18, v7, v19);
    float v21;
    v21 = warp_sum_55(v20);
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
        v28 = hb_at_58(v0);
        unsigned int v29;
        v29 = v28 + v6;
        float v30;
        v30 = v26 * v21;
        return put_13(v1, v29, v30);
    } else {
        return ;
    }
}
__device__ void cls_warp_59(unsigned int * v0, float * v1, unsigned int v2){
    unsigned int v3;
    v3 = v2 / 32u;
    unsigned int v4;
    v4 = v2 % 32u;
    unsigned int v5;
    v5 = 7u;
    unsigned int v6;
    v6 = dim_of_15(v0);
    unsigned int v7;
    v7 = xb_at_38(v0);
    float v8;
    v8 = 0.0f;
    float v9;
    v9 = dot_warp_54(v0, v1, v5, v3, v6, v7, v4, v8);
    float v10;
    v10 = warp_sum_55(v9);
    bool v11;
    v11 = v4 == 0u;
    if (v11){
        unsigned int v12;
        v12 = logits_at_42(v0);
        unsigned int v13;
        v13 = v12 + v3;
        return put_13(v1, v13, v10);
    } else {
        return ;
    }
}
__device__ float sum_squares_61(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, float v4){
    while (1) {
        unsigned int v5;
        v5 = dim_of_15(v0);
        bool v6;
        v6 = v3 == v5;
        if (v6){
            return v4;
        } else {
            unsigned int v7;
            v7 = v2 + v3;
            float v8;
            v8 = cell_40(v1, v7);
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
__device__ float norm_row_60(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = dim_of_15(v0);
    unsigned int v5;
    v5 = x_at_56();
    unsigned int v6;
    v6 = 0u;
    float v7;
    v7 = 0.0f;
    float v8;
    v8 = sum_squares_61(v0, v1, v5, v6, v7);
    float v9;
    v9 = v8 / (float)v4;
    float v10;
    v10 = v9 + 1E-05f;
    float v11;
    v11 = 1.0f / sqrtf(v10);
    unsigned int v12;
    v12 = v2 + v3;
    float v13;
    v13 = weight_37(v0, v12);
    unsigned int v14;
    v14 = x_at_56();
    unsigned int v15;
    v15 = v14 + v3;
    float v16;
    v16 = cell_40(v1, v15);
    float v17;
    v17 = v11 * v16;
    float v18;
    v18 = v13 * v17;
    return v18;
}
__device__ unsigned int token_before_62(unsigned int * v0, float * v1, unsigned int v2){
    bool v3;
    v3 = v2 == 0u;
    if (v3){
        return 1u;
    } else {
        unsigned int v4;
        v4 = toks_at_49(v0);
        unsigned int v5;
        v5 = v4 + v2;
        unsigned int v6;
        v6 = v5 - 1u;
        float v7;
        v7 = cell_40(v1, v6);
        unsigned int v8;
        v8 = (unsigned int)v7;
        return v8;
    }
}
__device__ unsigned int chunk_rows_63(){
    return 180u;
}
__device__ unsigned int argmax_range_64(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    while (1) {
        bool v5;
        v5 = v2 >= v3;
        if (v5){
            return v4;
        } else {
            unsigned int v6;
            v6 = v2 + 1u;
            unsigned int v7;
            v7 = logits_at_42(v0);
            unsigned int v8;
            v8 = v7 + v2;
            float v9;
            v9 = cell_40(v1, v8);
            unsigned int v10;
            v10 = logits_at_42(v0);
            unsigned int v11;
            v11 = v10 + v4;
            float v12;
            v12 = cell_40(v1, v11);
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
__device__ unsigned int am_at_65(unsigned int * v0){
    unsigned int v1;
    v1 = att_at_47(v0);
    unsigned int v2;
    v2 = heads_of_18(v0);
    unsigned int v3;
    v3 = seq_of_35(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int chunk_count_67(unsigned int * v0){
    unsigned int v1;
    v1 = vocab_of_22(v0);
    unsigned int v2;
    v2 = chunk_rows_63();
    unsigned int v3;
    v3 = v1 + v2;
    unsigned int v4;
    v4 = v3 - 1u;
    unsigned int v5;
    v5 = chunk_rows_63();
    unsigned int v6;
    v6 = v4 / v5;
    return v6;
}
__device__ unsigned int reduce_chunks_66(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    while (1) {
        unsigned int v4;
        v4 = chunk_count_67(v0);
        bool v5;
        v5 = v2 >= v4;
        if (v5){
            return v3;
        } else {
            unsigned int v6;
            v6 = v2 + 1u;
            unsigned int v7;
            v7 = am_at_65(v0);
            unsigned int v8;
            v8 = 2u * v2;
            unsigned int v9;
            v9 = v7 + v8;
            float v10;
            v10 = cell_40(v1, v9);
            unsigned int v11;
            v11 = am_at_65(v0);
            unsigned int v12;
            v12 = 2u * v3;
            unsigned int v13;
            v13 = v11 + v12;
            float v14;
            v14 = cell_40(v1, v13);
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
__device__ float score_68(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        unsigned int v7;
        v7 = hs_of_36(v0);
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
            v12 = q_at_19(v0);
            unsigned int v13;
            v13 = v3 * v7;
            unsigned int v14;
            v14 = v12 + v13;
            unsigned int v15;
            v15 = v14 + v5;
            float v16;
            v16 = cell_40(v1, v15);
            unsigned int v17;
            v17 = kc_at_41(v0);
            unsigned int v18;
            v18 = cache_row_43(v0, v2, v4);
            unsigned int v19;
            v19 = v17 + v18;
            unsigned int v20;
            v20 = kv_mul_of_46(v0);
            unsigned int v21;
            v21 = v3 / v20;
            unsigned int v22;
            v22 = v21 * v7;
            unsigned int v23;
            v23 = v19 + v22;
            unsigned int v24;
            v24 = v23 + v5;
            float v25;
            v25 = cell_40(v1, v24);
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
__device__ void stage_lane_12(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = dim_of_15(v0);
    unsigned int v7;
    v7 = hidden_of_34(v0);
    bool v8;
    v8 = v2 == 0u;
    if (v8){
        unsigned int v9;
        v9 = xb_at_38(v0);
        unsigned int v10;
        v10 = v9 + v5;
        unsigned int v11;
        v11 = rms_base_21(v0);
        unsigned int v12;
        v12 = v3 * v6;
        unsigned int v13;
        v13 = v11 + v12;
        float v14;
        v14 = norm_row_60(v0, v1, v13, v5);
        return put_13(v1, v10, v14);
    } else {
        bool v15;
        v15 = v2 == 1u;
        if (v15){
            return qkv_lane_14(v0, v1, v3, v4, v5);
        } else {
            bool v16;
            v16 = v2 == 2u;
            if (v16){
                return attn_lane_45(v0, v1, v3, v4, v5);
            } else {
                bool v17;
                v17 = v2 == 3u;
                if (v17){
                    unsigned int v18;
                    v18 = wo_base_31(v0);
                    unsigned int v19;
                    v19 = v3 * v6;
                    unsigned int v20;
                    v20 = v19 * v6;
                    unsigned int v21;
                    v21 = v18 + v20;
                    unsigned int v22;
                    v22 = xb_at_38(v0);
                    return warp_add_53(v0, v1, v21, v6, v22, v5);
                } else {
                    bool v23;
                    v23 = v2 == 4u;
                    if (v23){
                        unsigned int v24;
                        v24 = xb_at_38(v0);
                        unsigned int v25;
                        v25 = v24 + v5;
                        unsigned int v26;
                        v26 = ffn_rms_base_30(v0);
                        unsigned int v27;
                        v27 = v3 * v6;
                        unsigned int v28;
                        v28 = v26 + v27;
                        float v29;
                        v29 = norm_row_60(v0, v1, v28, v5);
                        return put_13(v1, v25, v29);
                    } else {
                        bool v30;
                        v30 = v2 == 5u;
                        if (v30){
                            return ffn_warp_57(v0, v1, v3, v5);
                        } else {
                            bool v31;
                            v31 = v2 == 6u;
                            if (v31){
                                unsigned int v32;
                                v32 = w2_base_28(v0);
                                unsigned int v33;
                                v33 = v3 * v6;
                                unsigned int v34;
                                v34 = v33 * v7;
                                unsigned int v35;
                                v35 = v32 + v34;
                                unsigned int v36;
                                v36 = hb_at_58(v0);
                                return warp_add_53(v0, v1, v35, v7, v36, v5);
                            } else {
                                bool v37;
                                v37 = v2 == 7u;
                                if (v37){
                                    unsigned int v38;
                                    v38 = xb_at_38(v0);
                                    unsigned int v39;
                                    v39 = v38 + v5;
                                    unsigned int v40;
                                    v40 = final_rms_base_26(v0);
                                    float v41;
                                    v41 = norm_row_60(v0, v1, v40, v5);
                                    return put_13(v1, v39, v41);
                                } else {
                                    bool v42;
                                    v42 = v2 == 8u;
                                    if (v42){
                                        return cls_warp_59(v0, v1, v5);
                                    } else {
                                        bool v43;
                                        v43 = v2 == 9u;
                                        if (v43){
                                            unsigned int v44;
                                            v44 = x_at_56();
                                            unsigned int v45;
                                            v45 = v44 + v5;
                                            unsigned int v46;
                                            v46 = token_before_62(v0, v1, v4);
                                            unsigned int v47;
                                            v47 = v46 * v6;
                                            unsigned int v48;
                                            v48 = 7u + v47;
                                            unsigned int v49;
                                            v49 = v48 + v5;
                                            float v50;
                                            v50 = weight_37(v0, v49);
                                            return put_13(v1, v45, v50);
                                        } else {
                                            bool v51;
                                            v51 = v2 == 10u;
                                            if (v51){
                                                unsigned int v52;
                                                v52 = chunk_rows_63();
                                                unsigned int v53;
                                                v53 = v5 * v52;
                                                unsigned int v54;
                                                v54 = chunk_rows_63();
                                                unsigned int v55;
                                                v55 = v53 + v54;
                                                unsigned int v56;
                                                v56 = vocab_of_22(v0);
                                                bool v57;
                                                v57 = v55 < v56;
                                                unsigned int v59;
                                                if (v57){
                                                    v59 = v55;
                                                } else {
                                                    v59 = vocab_of_22(v0);
                                                }
                                                unsigned int v60;
                                                v60 = v53 + 1u;
                                                unsigned int v61;
                                                v61 = argmax_range_64(v0, v1, v60, v59, v53);
                                                unsigned int v62;
                                                v62 = am_at_65(v0);
                                                unsigned int v63;
                                                v63 = 2u * v5;
                                                unsigned int v64;
                                                v64 = v62 + v63;
                                                unsigned int v65;
                                                v65 = logits_at_42(v0);
                                                unsigned int v66;
                                                v66 = v65 + v61;
                                                float v67;
                                                v67 = cell_40(v1, v66);
                                                put_13(v1, v64, v67);
                                                unsigned int v68;
                                                v68 = am_at_65(v0);
                                                unsigned int v69;
                                                v69 = v68 + v63;
                                                unsigned int v70;
                                                v70 = v69 + 1u;
                                                float v71;
                                                v71 = (float)v61;
                                                return put_13(v1, v70, v71);
                                            } else {
                                                bool v72;
                                                v72 = v2 == 11u;
                                                if (v72){
                                                    unsigned int v73;
                                                    v73 = saved_at_48(v0);
                                                    unsigned int v74;
                                                    v74 = v73 + v5;
                                                    unsigned int v75;
                                                    v75 = logits_at_42(v0);
                                                    unsigned int v76;
                                                    v76 = v75 + v5;
                                                    float v77;
                                                    v77 = cell_40(v1, v76);
                                                    return put_13(v1, v74, v77);
                                                } else {
                                                    bool v78;
                                                    v78 = v2 == 13u;
                                                    if (v78){
                                                        unsigned int v79;
                                                        v79 = 1u;
                                                        unsigned int v80;
                                                        v80 = 0u;
                                                        unsigned int v81;
                                                        v81 = reduce_chunks_66(v0, v1, v79, v80);
                                                        unsigned int v82;
                                                        v82 = toks_at_49(v0);
                                                        unsigned int v83;
                                                        v83 = v82 + v4;
                                                        unsigned int v84;
                                                        v84 = am_at_65(v0);
                                                        unsigned int v85;
                                                        v85 = 2u * v81;
                                                        unsigned int v86;
                                                        v86 = v84 + v85;
                                                        unsigned int v87;
                                                        v87 = v86 + 1u;
                                                        float v88;
                                                        v88 = cell_40(v1, v87);
                                                        return put_13(v1, v83, v88);
                                                    } else {
                                                        unsigned int v89;
                                                        v89 = v4 + 1u;
                                                        unsigned int v90;
                                                        v90 = v5 / v89;
                                                        unsigned int v91;
                                                        v91 = v5 % v89;
                                                        unsigned int v92;
                                                        v92 = att_at_47(v0);
                                                        unsigned int v93;
                                                        v93 = seq_of_35(v0);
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
                                                        v99 = score_68(v0, v1, v3, v90, v91, v97, v98);
                                                        return put_13(v1, v96, v99);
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
__device__ void lane_body_11(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = threadIdx.x + blockIdx.x * blockDim.x;
    bool v7;
    v7 = v6 < v5;
    if (v7){
        return stage_lane_12(v1, v0, v2, v3, v4, v6);
    } else {
        return ;
    }
}
__device__ unsigned int dim_of_85(unsigned int * v0){
    return 512u;
}
__device__ unsigned int kv_heads_of_87(unsigned int * v0){
    return 8u;
}
__device__ unsigned int heads_of_88(unsigned int * v0){
    return 8u;
}
__device__ unsigned int kv_dim_of_86(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_85(v0);
    unsigned int v2;
    v2 = kv_heads_of_87(v0);
    unsigned int v3;
    v3 = v1 * v2;
    unsigned int v4;
    v4 = heads_of_88(v0);
    unsigned int v5;
    v5 = v3 / v4;
    return v5;
}
__device__ unsigned int q_at_89(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_85(v0);
    unsigned int v2;
    v2 = 2u * v1;
    return v2;
}
__device__ unsigned int vocab_of_92(unsigned int * v0){
    return 32000u;
}
__device__ unsigned int rms_base_91(unsigned int * v0){
    unsigned int v1;
    v1 = vocab_of_92(v0);
    unsigned int v2;
    v2 = dim_of_85(v0);
    unsigned int v3;
    v3 = v1 * v2;
    unsigned int v4;
    v4 = 7u + v3;
    return v4;
}
__device__ unsigned int layers_of_93(unsigned int * v0){
    return 8u;
}
__device__ unsigned int wq_base_90(unsigned int * v0){
    unsigned int v1;
    v1 = rms_base_91(v0);
    unsigned int v2;
    v2 = layers_of_93(v0);
    unsigned int v3;
    v3 = dim_of_85(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int wk_base_103(unsigned int * v0){
    unsigned int v1;
    v1 = wq_base_90(v0);
    unsigned int v2;
    v2 = layers_of_93(v0);
    unsigned int v3;
    v3 = dim_of_85(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = dim_of_85(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int wv_base_102(unsigned int * v0){
    unsigned int v1;
    v1 = wk_base_103(v0);
    unsigned int v2;
    v2 = layers_of_93(v0);
    unsigned int v3;
    v3 = dim_of_85(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_86(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int wo_base_101(unsigned int * v0){
    unsigned int v1;
    v1 = wv_base_102(v0);
    unsigned int v2;
    v2 = layers_of_93(v0);
    unsigned int v3;
    v3 = dim_of_85(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_86(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int ffn_rms_base_100(unsigned int * v0){
    unsigned int v1;
    v1 = wo_base_101(v0);
    unsigned int v2;
    v2 = layers_of_93(v0);
    unsigned int v3;
    v3 = dim_of_85(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = dim_of_85(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int w1_base_99(unsigned int * v0){
    unsigned int v1;
    v1 = ffn_rms_base_100(v0);
    unsigned int v2;
    v2 = layers_of_93(v0);
    unsigned int v3;
    v3 = dim_of_85(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int hidden_of_104(unsigned int * v0){
    return 1376u;
}
__device__ unsigned int w2_base_98(unsigned int * v0){
    unsigned int v1;
    v1 = w1_base_99(v0);
    unsigned int v2;
    v2 = layers_of_93(v0);
    unsigned int v3;
    v3 = dim_of_85(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_104(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int w3_base_97(unsigned int * v0){
    unsigned int v1;
    v1 = w2_base_98(v0);
    unsigned int v2;
    v2 = layers_of_93(v0);
    unsigned int v3;
    v3 = dim_of_85(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_104(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int final_rms_base_96(unsigned int * v0){
    unsigned int v1;
    v1 = w3_base_97(v0);
    unsigned int v2;
    v2 = layers_of_93(v0);
    unsigned int v3;
    v3 = dim_of_85(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_104(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int seq_of_105(unsigned int * v0){
    return 1024u;
}
__device__ unsigned int hs_of_106(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_85(v0);
    unsigned int v2;
    v2 = heads_of_88(v0);
    unsigned int v3;
    v3 = v1 / v2;
    return v3;
}
__device__ unsigned int rope_base_95(unsigned int * v0){
    unsigned int v1;
    v1 = final_rms_base_96(v0);
    unsigned int v2;
    v2 = dim_of_85(v0);
    unsigned int v3;
    v3 = v1 + v2;
    unsigned int v4;
    v4 = seq_of_105(v0);
    unsigned int v5;
    v5 = hs_of_106(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v3 + v6;
    return v7;
}
__device__ unsigned int xb_at_107(unsigned int * v0){
    return dim_of_85(v0);
}
__device__ float dot_108(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7, float v8){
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
            v13 = weight_37(v0, v12);
            unsigned int v14;
            v14 = v6 + v7;
            float v15;
            v15 = cell_40(v1, v14);
            unsigned int v16;
            v16 = v7 + 1u;
            float v17;
            v17 = fmaf(v13, v15, v8);
            {
                unsigned int * tmp76 = v0;
                float * tmp77 = v1;
                unsigned int tmp78 = v2;
                unsigned int tmp79 = v3;
                unsigned int tmp80 = v4;
                unsigned int tmp81 = v5;
                unsigned int tmp82 = v6;
                unsigned int tmp83 = v16;
                float tmp84 = v17;
                v0 = tmp76;
                v1 = tmp77;
                v2 = tmp78;
                v3 = tmp79;
                v4 = tmp80;
                v5 = tmp81;
                v6 = tmp82;
                v7 = tmp83;
                v8 = tmp84;
            }
            continue;
        }
    }
}
__device__ float roped_94(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = v5 % 2u;
    unsigned int v7;
    v7 = v5 - v6;
    unsigned int v8;
    v8 = rope_base_95(v0);
    unsigned int v9;
    v9 = dim_of_85(v0);
    unsigned int v10;
    v10 = v4 * v9;
    unsigned int v11;
    v11 = v8 + v10;
    unsigned int v12;
    v12 = v11 + v7;
    float v13;
    v13 = weight_37(v0, v12);
    unsigned int v14;
    v14 = v12 + 1u;
    float v15;
    v15 = weight_37(v0, v14);
    unsigned int v16;
    v16 = dim_of_85(v0);
    unsigned int v17;
    v17 = xb_at_107(v0);
    unsigned int v18;
    v18 = 0u;
    float v19;
    v19 = 0.0f;
    float v20;
    v20 = dot_108(v0, v1, v2, v7, v16, v3, v17, v18, v19);
    unsigned int v21;
    v21 = v7 + 1u;
    unsigned int v22;
    v22 = dim_of_85(v0);
    unsigned int v23;
    v23 = xb_at_107(v0);
    unsigned int v24;
    v24 = 0u;
    float v25;
    v25 = 0.0f;
    float v26;
    v26 = dot_108(v0, v1, v2, v21, v22, v3, v23, v24, v25);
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
__device__ unsigned int logits_at_110(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_85(v0);
    unsigned int v2;
    v2 = 3u * v1;
    unsigned int v3;
    v3 = hidden_of_104(v0);
    unsigned int v4;
    v4 = v2 + v3;
    return v4;
}
__device__ unsigned int kc_at_109(unsigned int * v0){
    unsigned int v1;
    v1 = logits_at_110(v0);
    unsigned int v2;
    v2 = vocab_of_92(v0);
    unsigned int v3;
    v3 = v1 + v2;
    return v3;
}
__device__ unsigned int cache_row_111(unsigned int * v0, unsigned int v1, unsigned int v2){
    unsigned int v3;
    v3 = seq_of_105(v0);
    unsigned int v4;
    v4 = v1 * v3;
    unsigned int v5;
    v5 = v4 + v2;
    unsigned int v6;
    v6 = kv_dim_of_86(v0);
    unsigned int v7;
    v7 = v5 * v6;
    return v7;
}
__device__ unsigned int vc_at_112(unsigned int * v0){
    unsigned int v1;
    v1 = kc_at_109(v0);
    unsigned int v2;
    v2 = layers_of_93(v0);
    unsigned int v3;
    v3 = seq_of_105(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_86(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ void qkv_lane_84(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = dim_of_85(v0);
    unsigned int v6;
    v6 = kv_dim_of_86(v0);
    bool v7;
    v7 = v4 < v5;
    if (v7){
        unsigned int v8;
        v8 = q_at_89(v0);
        unsigned int v9;
        v9 = v8 + v4;
        unsigned int v10;
        v10 = wq_base_90(v0);
        unsigned int v11;
        v11 = v2 * v5;
        unsigned int v12;
        v12 = v11 * v5;
        unsigned int v13;
        v13 = v10 + v12;
        float v14;
        v14 = roped_94(v0, v1, v13, v5, v3, v4);
        return put_13(v1, v9, v14);
    } else {
        unsigned int v15;
        v15 = v5 + v6;
        bool v16;
        v16 = v4 < v15;
        if (v16){
            unsigned int v17;
            v17 = kc_at_109(v0);
            unsigned int v18;
            v18 = cache_row_111(v0, v2, v3);
            unsigned int v19;
            v19 = v17 + v18;
            unsigned int v20;
            v20 = v4 - v5;
            unsigned int v21;
            v21 = v19 + v20;
            unsigned int v22;
            v22 = wk_base_103(v0);
            unsigned int v23;
            v23 = v2 * v5;
            unsigned int v24;
            v24 = v23 * v6;
            unsigned int v25;
            v25 = v22 + v24;
            float v26;
            v26 = roped_94(v0, v1, v25, v6, v3, v20);
            return put_13(v1, v21, v26);
        } else {
            unsigned int v27;
            v27 = vc_at_112(v0);
            unsigned int v28;
            v28 = cache_row_111(v0, v2, v3);
            unsigned int v29;
            v29 = v27 + v28;
            unsigned int v30;
            v30 = v4 - v5;
            unsigned int v31;
            v31 = v30 - v6;
            unsigned int v32;
            v32 = v29 + v31;
            unsigned int v33;
            v33 = wv_base_102(v0);
            unsigned int v34;
            v34 = v2 * v5;
            unsigned int v35;
            v35 = v34 * v6;
            unsigned int v36;
            v36 = v33 + v35;
            unsigned int v37;
            v37 = xb_at_107(v0);
            unsigned int v38;
            v38 = 0u;
            float v39;
            v39 = 0.0f;
            float v40;
            v40 = dot_108(v0, v1, v36, v31, v5, v6, v37, v38, v39);
            return put_13(v1, v32, v40);
        }
    }
}
__device__ unsigned int kv_mul_of_114(unsigned int * v0){
    unsigned int v1;
    v1 = heads_of_88(v0);
    unsigned int v2;
    v2 = kv_heads_of_87(v0);
    unsigned int v3;
    v3 = v1 / v2;
    return v3;
}
__device__ unsigned int toks_at_117(unsigned int * v0){
    unsigned int v1;
    v1 = vc_at_112(v0);
    unsigned int v2;
    v2 = layers_of_93(v0);
    unsigned int v3;
    v3 = seq_of_105(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_86(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int saved_at_116(unsigned int * v0){
    unsigned int v1;
    v1 = toks_at_117(v0);
    unsigned int v2;
    v2 = seq_of_105(v0);
    unsigned int v3;
    v3 = v1 + v2;
    return v3;
}
__device__ unsigned int att_at_115(unsigned int * v0){
    unsigned int v1;
    v1 = saved_at_116(v0);
    unsigned int v2;
    v2 = vocab_of_92(v0);
    unsigned int v3;
    v3 = v1 + v2;
    return v3;
}
__device__ float max_score_118(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        bool v7;
        v7 = v5 > v4;
        if (v7){
            return v6;
        } else {
            unsigned int v8;
            v8 = att_at_115(v0);
            unsigned int v9;
            v9 = seq_of_105(v0);
            unsigned int v10;
            v10 = v3 * v9;
            unsigned int v11;
            v11 = v8 + v10;
            unsigned int v12;
            v12 = v11 + v5;
            float v13;
            v13 = cell_40(v1, v12);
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
                unsigned int * tmp85 = v0;
                float * tmp86 = v1;
                unsigned int tmp87 = v2;
                unsigned int tmp88 = v3;
                unsigned int tmp89 = v4;
                unsigned int tmp90 = v14;
                float tmp91 = v16;
                v0 = tmp85;
                v1 = tmp86;
                v2 = tmp87;
                v3 = tmp88;
                v4 = tmp89;
                v5 = tmp90;
                v6 = tmp91;
            }
            continue;
        }
    }
}
__device__ float exp_sum_119(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, unsigned int v6, float v7){
    while (1) {
        bool v8;
        v8 = v6 > v4;
        if (v8){
            return v7;
        } else {
            unsigned int v9;
            v9 = att_at_115(v0);
            unsigned int v10;
            v10 = seq_of_105(v0);
            unsigned int v11;
            v11 = v3 * v10;
            unsigned int v12;
            v12 = v9 + v11;
            unsigned int v13;
            v13 = v12 + v6;
            float v14;
            v14 = cell_40(v1, v13);
            float v15;
            v15 = expf(v14 - v5);
            unsigned int v16;
            v16 = v6 + 1u;
            float v17;
            v17 = v7 + v15;
            {
                unsigned int * tmp92 = v0;
                float * tmp93 = v1;
                unsigned int tmp94 = v2;
                unsigned int tmp95 = v3;
                unsigned int tmp96 = v4;
                float tmp97 = v5;
                unsigned int tmp98 = v16;
                float tmp99 = v17;
                v0 = tmp92;
                v1 = tmp93;
                v2 = tmp94;
                v3 = tmp95;
                v4 = tmp96;
                v5 = tmp97;
                v6 = tmp98;
                v7 = tmp99;
            }
            continue;
        }
    }
}
__device__ float mix_120(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, float v6, unsigned int v7, unsigned int v8, float v9){
    while (1) {
        bool v10;
        v10 = v8 > v4;
        if (v10){
            return v9;
        } else {
            unsigned int v11;
            v11 = att_at_115(v0);
            unsigned int v12;
            v12 = seq_of_105(v0);
            unsigned int v13;
            v13 = v3 * v12;
            unsigned int v14;
            v14 = v11 + v13;
            unsigned int v15;
            v15 = v14 + v8;
            float v16;
            v16 = cell_40(v1, v15);
            float v17;
            v17 = expf(v16 - v5);
            float v18;
            v18 = v17 / v6;
            unsigned int v19;
            v19 = vc_at_112(v0);
            unsigned int v20;
            v20 = cache_row_111(v0, v2, v8);
            unsigned int v21;
            v21 = v19 + v20;
            unsigned int v22;
            v22 = v21 + v7;
            float v23;
            v23 = cell_40(v1, v22);
            unsigned int v24;
            v24 = v8 + 1u;
            float v25;
            v25 = fmaf(v18, v23, v9);
            {
                unsigned int * tmp100 = v0;
                float * tmp101 = v1;
                unsigned int tmp102 = v2;
                unsigned int tmp103 = v3;
                unsigned int tmp104 = v4;
                float tmp105 = v5;
                float tmp106 = v6;
                unsigned int tmp107 = v7;
                unsigned int tmp108 = v24;
                float tmp109 = v25;
                v0 = tmp100;
                v1 = tmp101;
                v2 = tmp102;
                v3 = tmp103;
                v4 = tmp104;
                v5 = tmp105;
                v6 = tmp106;
                v7 = tmp107;
                v8 = tmp108;
                v9 = tmp109;
            }
            continue;
        }
    }
}
__device__ void attn_lane_113(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = hs_of_106(v0);
    unsigned int v6;
    v6 = v4 / v5;
    unsigned int v7;
    v7 = kv_mul_of_114(v0);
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
    v13 = att_at_115(v0);
    unsigned int v14;
    v14 = seq_of_105(v0);
    unsigned int v15;
    v15 = v6 * v14;
    unsigned int v16;
    v16 = v13 + v15;
    float v17;
    v17 = cell_40(v1, v16);
    float v18;
    v18 = max_score_118(v0, v1, v2, v6, v3, v12, v17);
    unsigned int v19;
    v19 = 0u;
    float v20;
    v20 = 0.0f;
    float v21;
    v21 = exp_sum_119(v0, v1, v2, v6, v3, v18, v19, v20);
    unsigned int v22;
    v22 = xb_at_107(v0);
    unsigned int v23;
    v23 = v22 + v4;
    unsigned int v24;
    v24 = 0u;
    float v25;
    v25 = 0.0f;
    float v26;
    v26 = mix_120(v0, v1, v2, v6, v3, v18, v21, v11, v24, v25);
    return put_13(v1, v23, v26);
}
__device__ float dot_warp_122(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7){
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
            v12 = weight_37(v0, v11);
            unsigned int v13;
            v13 = v5 + v6;
            float v14;
            v14 = cell_40(v1, v13);
            unsigned int v15;
            v15 = v6 + 32u;
            float v16;
            v16 = fmaf(v12, v14, v7);
            {
                unsigned int * tmp110 = v0;
                float * tmp111 = v1;
                unsigned int tmp112 = v2;
                unsigned int tmp113 = v3;
                unsigned int tmp114 = v4;
                unsigned int tmp115 = v5;
                unsigned int tmp116 = v15;
                float tmp117 = v16;
                v0 = tmp110;
                v1 = tmp111;
                v2 = tmp112;
                v3 = tmp113;
                v4 = tmp114;
                v5 = tmp115;
                v6 = tmp116;
                v7 = tmp117;
            }
            continue;
        }
    }
}
__device__ void warp_add_121(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = v5 / 32u;
    unsigned int v7;
    v7 = v5 % 32u;
    float v8;
    v8 = 0.0f;
    float v9;
    v9 = dot_warp_122(v0, v1, v2, v6, v3, v4, v7, v8);
    float v10;
    v10 = warp_sum_55(v9);
    bool v11;
    v11 = v7 == 0u;
    if (v11){
        unsigned int v12;
        v12 = x_at_56();
        unsigned int v13;
        v13 = v12 + v6;
        unsigned int v14;
        v14 = x_at_56();
        unsigned int v15;
        v15 = v14 + v6;
        float v16;
        v16 = cell_40(v1, v15);
        float v17;
        v17 = v16 + v10;
        return put_13(v1, v13, v17);
    } else {
        return ;
    }
}
__device__ unsigned int hb_at_124(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_85(v0);
    unsigned int v2;
    v2 = 3u * v1;
    return v2;
}
__device__ void ffn_warp_123(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = dim_of_85(v0);
    unsigned int v5;
    v5 = hidden_of_104(v0);
    unsigned int v6;
    v6 = v3 / 32u;
    unsigned int v7;
    v7 = v3 % 32u;
    unsigned int v8;
    v8 = w1_base_99(v0);
    unsigned int v9;
    v9 = v2 * v4;
    unsigned int v10;
    v10 = v9 * v5;
    unsigned int v11;
    v11 = v8 + v10;
    unsigned int v12;
    v12 = xb_at_107(v0);
    float v13;
    v13 = 0.0f;
    float v14;
    v14 = dot_warp_122(v0, v1, v11, v6, v4, v12, v7, v13);
    float v15;
    v15 = warp_sum_55(v14);
    unsigned int v16;
    v16 = w3_base_97(v0);
    unsigned int v17;
    v17 = v16 + v10;
    unsigned int v18;
    v18 = xb_at_107(v0);
    float v19;
    v19 = 0.0f;
    float v20;
    v20 = dot_warp_122(v0, v1, v17, v6, v4, v18, v7, v19);
    float v21;
    v21 = warp_sum_55(v20);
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
        v28 = hb_at_124(v0);
        unsigned int v29;
        v29 = v28 + v6;
        float v30;
        v30 = v26 * v21;
        return put_13(v1, v29, v30);
    } else {
        return ;
    }
}
__device__ void cls_warp_125(unsigned int * v0, float * v1, unsigned int v2){
    unsigned int v3;
    v3 = v2 / 32u;
    unsigned int v4;
    v4 = v2 % 32u;
    unsigned int v5;
    v5 = 7u;
    unsigned int v6;
    v6 = dim_of_85(v0);
    unsigned int v7;
    v7 = xb_at_107(v0);
    float v8;
    v8 = 0.0f;
    float v9;
    v9 = dot_warp_122(v0, v1, v5, v3, v6, v7, v4, v8);
    float v10;
    v10 = warp_sum_55(v9);
    bool v11;
    v11 = v4 == 0u;
    if (v11){
        unsigned int v12;
        v12 = logits_at_110(v0);
        unsigned int v13;
        v13 = v12 + v3;
        return put_13(v1, v13, v10);
    } else {
        return ;
    }
}
__device__ float sum_squares_127(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, float v4){
    while (1) {
        unsigned int v5;
        v5 = dim_of_85(v0);
        bool v6;
        v6 = v3 == v5;
        if (v6){
            return v4;
        } else {
            unsigned int v7;
            v7 = v2 + v3;
            float v8;
            v8 = cell_40(v1, v7);
            unsigned int v9;
            v9 = v3 + 1u;
            float v10;
            v10 = fmaf(v8, v8, v4);
            {
                unsigned int * tmp118 = v0;
                float * tmp119 = v1;
                unsigned int tmp120 = v2;
                unsigned int tmp121 = v9;
                float tmp122 = v10;
                v0 = tmp118;
                v1 = tmp119;
                v2 = tmp120;
                v3 = tmp121;
                v4 = tmp122;
            }
            continue;
        }
    }
}
__device__ float norm_row_126(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = dim_of_85(v0);
    unsigned int v5;
    v5 = x_at_56();
    unsigned int v6;
    v6 = 0u;
    float v7;
    v7 = 0.0f;
    float v8;
    v8 = sum_squares_127(v0, v1, v5, v6, v7);
    float v9;
    v9 = v8 / (float)v4;
    float v10;
    v10 = v9 + 1E-05f;
    float v11;
    v11 = 1.0f / sqrtf(v10);
    unsigned int v12;
    v12 = v2 + v3;
    float v13;
    v13 = weight_37(v0, v12);
    unsigned int v14;
    v14 = x_at_56();
    unsigned int v15;
    v15 = v14 + v3;
    float v16;
    v16 = cell_40(v1, v15);
    float v17;
    v17 = v11 * v16;
    float v18;
    v18 = v13 * v17;
    return v18;
}
__device__ unsigned int token_before_128(unsigned int * v0, float * v1, unsigned int v2){
    bool v3;
    v3 = v2 == 0u;
    if (v3){
        return 1u;
    } else {
        unsigned int v4;
        v4 = toks_at_117(v0);
        unsigned int v5;
        v5 = v4 + v2;
        unsigned int v6;
        v6 = v5 - 1u;
        float v7;
        v7 = cell_40(v1, v6);
        unsigned int v8;
        v8 = (unsigned int)v7;
        return v8;
    }
}
__device__ unsigned int argmax_range_129(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    while (1) {
        bool v5;
        v5 = v2 >= v3;
        if (v5){
            return v4;
        } else {
            unsigned int v6;
            v6 = v2 + 1u;
            unsigned int v7;
            v7 = logits_at_110(v0);
            unsigned int v8;
            v8 = v7 + v2;
            float v9;
            v9 = cell_40(v1, v8);
            unsigned int v10;
            v10 = logits_at_110(v0);
            unsigned int v11;
            v11 = v10 + v4;
            float v12;
            v12 = cell_40(v1, v11);
            bool v13;
            v13 = v9 > v12;
            unsigned int v14;
            if (v13){
                v14 = v2;
            } else {
                v14 = v4;
            }
            {
                unsigned int * tmp123 = v0;
                float * tmp124 = v1;
                unsigned int tmp125 = v6;
                unsigned int tmp126 = v3;
                unsigned int tmp127 = v14;
                v0 = tmp123;
                v1 = tmp124;
                v2 = tmp125;
                v3 = tmp126;
                v4 = tmp127;
            }
            continue;
        }
    }
}
__device__ unsigned int am_at_130(unsigned int * v0){
    unsigned int v1;
    v1 = att_at_115(v0);
    unsigned int v2;
    v2 = heads_of_88(v0);
    unsigned int v3;
    v3 = seq_of_105(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int chunk_count_132(unsigned int * v0){
    unsigned int v1;
    v1 = vocab_of_92(v0);
    unsigned int v2;
    v2 = chunk_rows_63();
    unsigned int v3;
    v3 = v1 + v2;
    unsigned int v4;
    v4 = v3 - 1u;
    unsigned int v5;
    v5 = chunk_rows_63();
    unsigned int v6;
    v6 = v4 / v5;
    return v6;
}
__device__ unsigned int reduce_chunks_131(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    while (1) {
        unsigned int v4;
        v4 = chunk_count_132(v0);
        bool v5;
        v5 = v2 >= v4;
        if (v5){
            return v3;
        } else {
            unsigned int v6;
            v6 = v2 + 1u;
            unsigned int v7;
            v7 = am_at_130(v0);
            unsigned int v8;
            v8 = 2u * v2;
            unsigned int v9;
            v9 = v7 + v8;
            float v10;
            v10 = cell_40(v1, v9);
            unsigned int v11;
            v11 = am_at_130(v0);
            unsigned int v12;
            v12 = 2u * v3;
            unsigned int v13;
            v13 = v11 + v12;
            float v14;
            v14 = cell_40(v1, v13);
            bool v15;
            v15 = v10 > v14;
            unsigned int v16;
            if (v15){
                v16 = v2;
            } else {
                v16 = v3;
            }
            {
                unsigned int * tmp128 = v0;
                float * tmp129 = v1;
                unsigned int tmp130 = v6;
                unsigned int tmp131 = v16;
                v0 = tmp128;
                v1 = tmp129;
                v2 = tmp130;
                v3 = tmp131;
            }
            continue;
        }
    }
}
__device__ float score_133(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        unsigned int v7;
        v7 = hs_of_106(v0);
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
            v12 = q_at_89(v0);
            unsigned int v13;
            v13 = v3 * v7;
            unsigned int v14;
            v14 = v12 + v13;
            unsigned int v15;
            v15 = v14 + v5;
            float v16;
            v16 = cell_40(v1, v15);
            unsigned int v17;
            v17 = kc_at_109(v0);
            unsigned int v18;
            v18 = cache_row_111(v0, v2, v4);
            unsigned int v19;
            v19 = v17 + v18;
            unsigned int v20;
            v20 = kv_mul_of_114(v0);
            unsigned int v21;
            v21 = v3 / v20;
            unsigned int v22;
            v22 = v21 * v7;
            unsigned int v23;
            v23 = v19 + v22;
            unsigned int v24;
            v24 = v23 + v5;
            float v25;
            v25 = cell_40(v1, v24);
            unsigned int v26;
            v26 = v5 + 1u;
            float v27;
            v27 = fmaf(v16, v25, v6);
            {
                unsigned int * tmp132 = v0;
                float * tmp133 = v1;
                unsigned int tmp134 = v2;
                unsigned int tmp135 = v3;
                unsigned int tmp136 = v4;
                unsigned int tmp137 = v26;
                float tmp138 = v27;
                v0 = tmp132;
                v1 = tmp133;
                v2 = tmp134;
                v3 = tmp135;
                v4 = tmp136;
                v5 = tmp137;
                v6 = tmp138;
            }
            continue;
        }
    }
}
__device__ void stage_lane_83(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = dim_of_85(v0);
    unsigned int v7;
    v7 = hidden_of_104(v0);
    bool v8;
    v8 = v2 == 0u;
    if (v8){
        unsigned int v9;
        v9 = xb_at_107(v0);
        unsigned int v10;
        v10 = v9 + v5;
        unsigned int v11;
        v11 = rms_base_91(v0);
        unsigned int v12;
        v12 = v3 * v6;
        unsigned int v13;
        v13 = v11 + v12;
        float v14;
        v14 = norm_row_126(v0, v1, v13, v5);
        return put_13(v1, v10, v14);
    } else {
        bool v15;
        v15 = v2 == 1u;
        if (v15){
            return qkv_lane_84(v0, v1, v3, v4, v5);
        } else {
            bool v16;
            v16 = v2 == 2u;
            if (v16){
                return attn_lane_113(v0, v1, v3, v4, v5);
            } else {
                bool v17;
                v17 = v2 == 3u;
                if (v17){
                    unsigned int v18;
                    v18 = wo_base_101(v0);
                    unsigned int v19;
                    v19 = v3 * v6;
                    unsigned int v20;
                    v20 = v19 * v6;
                    unsigned int v21;
                    v21 = v18 + v20;
                    unsigned int v22;
                    v22 = xb_at_107(v0);
                    return warp_add_121(v0, v1, v21, v6, v22, v5);
                } else {
                    bool v23;
                    v23 = v2 == 4u;
                    if (v23){
                        unsigned int v24;
                        v24 = xb_at_107(v0);
                        unsigned int v25;
                        v25 = v24 + v5;
                        unsigned int v26;
                        v26 = ffn_rms_base_100(v0);
                        unsigned int v27;
                        v27 = v3 * v6;
                        unsigned int v28;
                        v28 = v26 + v27;
                        float v29;
                        v29 = norm_row_126(v0, v1, v28, v5);
                        return put_13(v1, v25, v29);
                    } else {
                        bool v30;
                        v30 = v2 == 5u;
                        if (v30){
                            return ffn_warp_123(v0, v1, v3, v5);
                        } else {
                            bool v31;
                            v31 = v2 == 6u;
                            if (v31){
                                unsigned int v32;
                                v32 = w2_base_98(v0);
                                unsigned int v33;
                                v33 = v3 * v6;
                                unsigned int v34;
                                v34 = v33 * v7;
                                unsigned int v35;
                                v35 = v32 + v34;
                                unsigned int v36;
                                v36 = hb_at_124(v0);
                                return warp_add_121(v0, v1, v35, v7, v36, v5);
                            } else {
                                bool v37;
                                v37 = v2 == 7u;
                                if (v37){
                                    unsigned int v38;
                                    v38 = xb_at_107(v0);
                                    unsigned int v39;
                                    v39 = v38 + v5;
                                    unsigned int v40;
                                    v40 = final_rms_base_96(v0);
                                    float v41;
                                    v41 = norm_row_126(v0, v1, v40, v5);
                                    return put_13(v1, v39, v41);
                                } else {
                                    bool v42;
                                    v42 = v2 == 8u;
                                    if (v42){
                                        return cls_warp_125(v0, v1, v5);
                                    } else {
                                        bool v43;
                                        v43 = v2 == 9u;
                                        if (v43){
                                            unsigned int v44;
                                            v44 = x_at_56();
                                            unsigned int v45;
                                            v45 = v44 + v5;
                                            unsigned int v46;
                                            v46 = token_before_128(v0, v1, v4);
                                            unsigned int v47;
                                            v47 = v46 * v6;
                                            unsigned int v48;
                                            v48 = 7u + v47;
                                            unsigned int v49;
                                            v49 = v48 + v5;
                                            float v50;
                                            v50 = weight_37(v0, v49);
                                            return put_13(v1, v45, v50);
                                        } else {
                                            bool v51;
                                            v51 = v2 == 10u;
                                            if (v51){
                                                unsigned int v52;
                                                v52 = chunk_rows_63();
                                                unsigned int v53;
                                                v53 = v5 * v52;
                                                unsigned int v54;
                                                v54 = chunk_rows_63();
                                                unsigned int v55;
                                                v55 = v53 + v54;
                                                unsigned int v56;
                                                v56 = vocab_of_92(v0);
                                                bool v57;
                                                v57 = v55 < v56;
                                                unsigned int v59;
                                                if (v57){
                                                    v59 = v55;
                                                } else {
                                                    v59 = vocab_of_92(v0);
                                                }
                                                unsigned int v60;
                                                v60 = v53 + 1u;
                                                unsigned int v61;
                                                v61 = argmax_range_129(v0, v1, v60, v59, v53);
                                                unsigned int v62;
                                                v62 = am_at_130(v0);
                                                unsigned int v63;
                                                v63 = 2u * v5;
                                                unsigned int v64;
                                                v64 = v62 + v63;
                                                unsigned int v65;
                                                v65 = logits_at_110(v0);
                                                unsigned int v66;
                                                v66 = v65 + v61;
                                                float v67;
                                                v67 = cell_40(v1, v66);
                                                put_13(v1, v64, v67);
                                                unsigned int v68;
                                                v68 = am_at_130(v0);
                                                unsigned int v69;
                                                v69 = v68 + v63;
                                                unsigned int v70;
                                                v70 = v69 + 1u;
                                                float v71;
                                                v71 = (float)v61;
                                                return put_13(v1, v70, v71);
                                            } else {
                                                bool v72;
                                                v72 = v2 == 11u;
                                                if (v72){
                                                    unsigned int v73;
                                                    v73 = saved_at_116(v0);
                                                    unsigned int v74;
                                                    v74 = v73 + v5;
                                                    unsigned int v75;
                                                    v75 = logits_at_110(v0);
                                                    unsigned int v76;
                                                    v76 = v75 + v5;
                                                    float v77;
                                                    v77 = cell_40(v1, v76);
                                                    return put_13(v1, v74, v77);
                                                } else {
                                                    bool v78;
                                                    v78 = v2 == 13u;
                                                    if (v78){
                                                        unsigned int v79;
                                                        v79 = 1u;
                                                        unsigned int v80;
                                                        v80 = 0u;
                                                        unsigned int v81;
                                                        v81 = reduce_chunks_131(v0, v1, v79, v80);
                                                        unsigned int v82;
                                                        v82 = toks_at_117(v0);
                                                        unsigned int v83;
                                                        v83 = v82 + v4;
                                                        unsigned int v84;
                                                        v84 = am_at_130(v0);
                                                        unsigned int v85;
                                                        v85 = 2u * v81;
                                                        unsigned int v86;
                                                        v86 = v84 + v85;
                                                        unsigned int v87;
                                                        v87 = v86 + 1u;
                                                        float v88;
                                                        v88 = cell_40(v1, v87);
                                                        return put_13(v1, v83, v88);
                                                    } else {
                                                        unsigned int v89;
                                                        v89 = v4 + 1u;
                                                        unsigned int v90;
                                                        v90 = v5 / v89;
                                                        unsigned int v91;
                                                        v91 = v5 % v89;
                                                        unsigned int v92;
                                                        v92 = att_at_115(v0);
                                                        unsigned int v93;
                                                        v93 = seq_of_105(v0);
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
                                                        v99 = score_133(v0, v1, v3, v90, v91, v97, v98);
                                                        return put_13(v1, v96, v99);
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
__device__ void lane_body_82(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = threadIdx.x + blockIdx.x * blockDim.x;
    bool v7;
    v7 = v6 < v5;
    if (v7){
        return stage_lane_83(v1, v0, v2, v3, v4, v6);
    } else {
        return ;
    }
}
__device__ unsigned int dim_of_149(unsigned int * v0){
    return 768u;
}
__device__ unsigned int kv_heads_of_151(unsigned int * v0){
    return 12u;
}
__device__ unsigned int heads_of_152(unsigned int * v0){
    return 12u;
}
__device__ unsigned int kv_dim_of_150(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_149(v0);
    unsigned int v2;
    v2 = kv_heads_of_151(v0);
    unsigned int v3;
    v3 = v1 * v2;
    unsigned int v4;
    v4 = heads_of_152(v0);
    unsigned int v5;
    v5 = v3 / v4;
    return v5;
}
__device__ unsigned int q_at_153(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_149(v0);
    unsigned int v2;
    v2 = 2u * v1;
    return v2;
}
__device__ unsigned int vocab_of_156(unsigned int * v0){
    return 32000u;
}
__device__ unsigned int rms_base_155(unsigned int * v0){
    unsigned int v1;
    v1 = vocab_of_156(v0);
    unsigned int v2;
    v2 = dim_of_149(v0);
    unsigned int v3;
    v3 = v1 * v2;
    unsigned int v4;
    v4 = 7u + v3;
    return v4;
}
__device__ unsigned int layers_of_157(unsigned int * v0){
    return 12u;
}
__device__ unsigned int wq_base_154(unsigned int * v0){
    unsigned int v1;
    v1 = rms_base_155(v0);
    unsigned int v2;
    v2 = layers_of_157(v0);
    unsigned int v3;
    v3 = dim_of_149(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int wk_base_167(unsigned int * v0){
    unsigned int v1;
    v1 = wq_base_154(v0);
    unsigned int v2;
    v2 = layers_of_157(v0);
    unsigned int v3;
    v3 = dim_of_149(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = dim_of_149(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int wv_base_166(unsigned int * v0){
    unsigned int v1;
    v1 = wk_base_167(v0);
    unsigned int v2;
    v2 = layers_of_157(v0);
    unsigned int v3;
    v3 = dim_of_149(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_150(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int wo_base_165(unsigned int * v0){
    unsigned int v1;
    v1 = wv_base_166(v0);
    unsigned int v2;
    v2 = layers_of_157(v0);
    unsigned int v3;
    v3 = dim_of_149(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_150(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int ffn_rms_base_164(unsigned int * v0){
    unsigned int v1;
    v1 = wo_base_165(v0);
    unsigned int v2;
    v2 = layers_of_157(v0);
    unsigned int v3;
    v3 = dim_of_149(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = dim_of_149(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int w1_base_163(unsigned int * v0){
    unsigned int v1;
    v1 = ffn_rms_base_164(v0);
    unsigned int v2;
    v2 = layers_of_157(v0);
    unsigned int v3;
    v3 = dim_of_149(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int hidden_of_168(unsigned int * v0){
    return 2048u;
}
__device__ unsigned int w2_base_162(unsigned int * v0){
    unsigned int v1;
    v1 = w1_base_163(v0);
    unsigned int v2;
    v2 = layers_of_157(v0);
    unsigned int v3;
    v3 = dim_of_149(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_168(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int w3_base_161(unsigned int * v0){
    unsigned int v1;
    v1 = w2_base_162(v0);
    unsigned int v2;
    v2 = layers_of_157(v0);
    unsigned int v3;
    v3 = dim_of_149(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_168(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int final_rms_base_160(unsigned int * v0){
    unsigned int v1;
    v1 = w3_base_161(v0);
    unsigned int v2;
    v2 = layers_of_157(v0);
    unsigned int v3;
    v3 = dim_of_149(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = hidden_of_168(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int seq_of_169(unsigned int * v0){
    return 1024u;
}
__device__ unsigned int hs_of_170(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_149(v0);
    unsigned int v2;
    v2 = heads_of_152(v0);
    unsigned int v3;
    v3 = v1 / v2;
    return v3;
}
__device__ unsigned int rope_base_159(unsigned int * v0){
    unsigned int v1;
    v1 = final_rms_base_160(v0);
    unsigned int v2;
    v2 = dim_of_149(v0);
    unsigned int v3;
    v3 = v1 + v2;
    unsigned int v4;
    v4 = seq_of_169(v0);
    unsigned int v5;
    v5 = hs_of_170(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v3 + v6;
    return v7;
}
__device__ unsigned int xb_at_171(unsigned int * v0){
    return dim_of_149(v0);
}
__device__ float dot_172(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7, float v8){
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
            v13 = weight_37(v0, v12);
            unsigned int v14;
            v14 = v6 + v7;
            float v15;
            v15 = cell_40(v1, v14);
            unsigned int v16;
            v16 = v7 + 1u;
            float v17;
            v17 = fmaf(v13, v15, v8);
            {
                unsigned int * tmp152 = v0;
                float * tmp153 = v1;
                unsigned int tmp154 = v2;
                unsigned int tmp155 = v3;
                unsigned int tmp156 = v4;
                unsigned int tmp157 = v5;
                unsigned int tmp158 = v6;
                unsigned int tmp159 = v16;
                float tmp160 = v17;
                v0 = tmp152;
                v1 = tmp153;
                v2 = tmp154;
                v3 = tmp155;
                v4 = tmp156;
                v5 = tmp157;
                v6 = tmp158;
                v7 = tmp159;
                v8 = tmp160;
            }
            continue;
        }
    }
}
__device__ float roped_158(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = v5 % 2u;
    unsigned int v7;
    v7 = v5 - v6;
    unsigned int v8;
    v8 = rope_base_159(v0);
    unsigned int v9;
    v9 = dim_of_149(v0);
    unsigned int v10;
    v10 = v4 * v9;
    unsigned int v11;
    v11 = v8 + v10;
    unsigned int v12;
    v12 = v11 + v7;
    float v13;
    v13 = weight_37(v0, v12);
    unsigned int v14;
    v14 = v12 + 1u;
    float v15;
    v15 = weight_37(v0, v14);
    unsigned int v16;
    v16 = dim_of_149(v0);
    unsigned int v17;
    v17 = xb_at_171(v0);
    unsigned int v18;
    v18 = 0u;
    float v19;
    v19 = 0.0f;
    float v20;
    v20 = dot_172(v0, v1, v2, v7, v16, v3, v17, v18, v19);
    unsigned int v21;
    v21 = v7 + 1u;
    unsigned int v22;
    v22 = dim_of_149(v0);
    unsigned int v23;
    v23 = xb_at_171(v0);
    unsigned int v24;
    v24 = 0u;
    float v25;
    v25 = 0.0f;
    float v26;
    v26 = dot_172(v0, v1, v2, v21, v22, v3, v23, v24, v25);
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
__device__ unsigned int logits_at_174(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_149(v0);
    unsigned int v2;
    v2 = 3u * v1;
    unsigned int v3;
    v3 = hidden_of_168(v0);
    unsigned int v4;
    v4 = v2 + v3;
    return v4;
}
__device__ unsigned int kc_at_173(unsigned int * v0){
    unsigned int v1;
    v1 = logits_at_174(v0);
    unsigned int v2;
    v2 = vocab_of_156(v0);
    unsigned int v3;
    v3 = v1 + v2;
    return v3;
}
__device__ unsigned int cache_row_175(unsigned int * v0, unsigned int v1, unsigned int v2){
    unsigned int v3;
    v3 = seq_of_169(v0);
    unsigned int v4;
    v4 = v1 * v3;
    unsigned int v5;
    v5 = v4 + v2;
    unsigned int v6;
    v6 = kv_dim_of_150(v0);
    unsigned int v7;
    v7 = v5 * v6;
    return v7;
}
__device__ unsigned int vc_at_176(unsigned int * v0){
    unsigned int v1;
    v1 = kc_at_173(v0);
    unsigned int v2;
    v2 = layers_of_157(v0);
    unsigned int v3;
    v3 = seq_of_169(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_150(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ void qkv_lane_148(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = dim_of_149(v0);
    unsigned int v6;
    v6 = kv_dim_of_150(v0);
    bool v7;
    v7 = v4 < v5;
    if (v7){
        unsigned int v8;
        v8 = q_at_153(v0);
        unsigned int v9;
        v9 = v8 + v4;
        unsigned int v10;
        v10 = wq_base_154(v0);
        unsigned int v11;
        v11 = v2 * v5;
        unsigned int v12;
        v12 = v11 * v5;
        unsigned int v13;
        v13 = v10 + v12;
        float v14;
        v14 = roped_158(v0, v1, v13, v5, v3, v4);
        return put_13(v1, v9, v14);
    } else {
        unsigned int v15;
        v15 = v5 + v6;
        bool v16;
        v16 = v4 < v15;
        if (v16){
            unsigned int v17;
            v17 = kc_at_173(v0);
            unsigned int v18;
            v18 = cache_row_175(v0, v2, v3);
            unsigned int v19;
            v19 = v17 + v18;
            unsigned int v20;
            v20 = v4 - v5;
            unsigned int v21;
            v21 = v19 + v20;
            unsigned int v22;
            v22 = wk_base_167(v0);
            unsigned int v23;
            v23 = v2 * v5;
            unsigned int v24;
            v24 = v23 * v6;
            unsigned int v25;
            v25 = v22 + v24;
            float v26;
            v26 = roped_158(v0, v1, v25, v6, v3, v20);
            return put_13(v1, v21, v26);
        } else {
            unsigned int v27;
            v27 = vc_at_176(v0);
            unsigned int v28;
            v28 = cache_row_175(v0, v2, v3);
            unsigned int v29;
            v29 = v27 + v28;
            unsigned int v30;
            v30 = v4 - v5;
            unsigned int v31;
            v31 = v30 - v6;
            unsigned int v32;
            v32 = v29 + v31;
            unsigned int v33;
            v33 = wv_base_166(v0);
            unsigned int v34;
            v34 = v2 * v5;
            unsigned int v35;
            v35 = v34 * v6;
            unsigned int v36;
            v36 = v33 + v35;
            unsigned int v37;
            v37 = xb_at_171(v0);
            unsigned int v38;
            v38 = 0u;
            float v39;
            v39 = 0.0f;
            float v40;
            v40 = dot_172(v0, v1, v36, v31, v5, v6, v37, v38, v39);
            return put_13(v1, v32, v40);
        }
    }
}
__device__ unsigned int kv_mul_of_178(unsigned int * v0){
    unsigned int v1;
    v1 = heads_of_152(v0);
    unsigned int v2;
    v2 = kv_heads_of_151(v0);
    unsigned int v3;
    v3 = v1 / v2;
    return v3;
}
__device__ unsigned int toks_at_181(unsigned int * v0){
    unsigned int v1;
    v1 = vc_at_176(v0);
    unsigned int v2;
    v2 = layers_of_157(v0);
    unsigned int v3;
    v3 = seq_of_169(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = kv_dim_of_150(v0);
    unsigned int v6;
    v6 = v4 * v5;
    unsigned int v7;
    v7 = v1 + v6;
    return v7;
}
__device__ unsigned int saved_at_180(unsigned int * v0){
    unsigned int v1;
    v1 = toks_at_181(v0);
    unsigned int v2;
    v2 = seq_of_169(v0);
    unsigned int v3;
    v3 = v1 + v2;
    return v3;
}
__device__ unsigned int att_at_179(unsigned int * v0){
    unsigned int v1;
    v1 = saved_at_180(v0);
    unsigned int v2;
    v2 = vocab_of_156(v0);
    unsigned int v3;
    v3 = v1 + v2;
    return v3;
}
__device__ float max_score_182(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        bool v7;
        v7 = v5 > v4;
        if (v7){
            return v6;
        } else {
            unsigned int v8;
            v8 = att_at_179(v0);
            unsigned int v9;
            v9 = seq_of_169(v0);
            unsigned int v10;
            v10 = v3 * v9;
            unsigned int v11;
            v11 = v8 + v10;
            unsigned int v12;
            v12 = v11 + v5;
            float v13;
            v13 = cell_40(v1, v12);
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
                unsigned int * tmp161 = v0;
                float * tmp162 = v1;
                unsigned int tmp163 = v2;
                unsigned int tmp164 = v3;
                unsigned int tmp165 = v4;
                unsigned int tmp166 = v14;
                float tmp167 = v16;
                v0 = tmp161;
                v1 = tmp162;
                v2 = tmp163;
                v3 = tmp164;
                v4 = tmp165;
                v5 = tmp166;
                v6 = tmp167;
            }
            continue;
        }
    }
}
__device__ float exp_sum_183(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, unsigned int v6, float v7){
    while (1) {
        bool v8;
        v8 = v6 > v4;
        if (v8){
            return v7;
        } else {
            unsigned int v9;
            v9 = att_at_179(v0);
            unsigned int v10;
            v10 = seq_of_169(v0);
            unsigned int v11;
            v11 = v3 * v10;
            unsigned int v12;
            v12 = v9 + v11;
            unsigned int v13;
            v13 = v12 + v6;
            float v14;
            v14 = cell_40(v1, v13);
            float v15;
            v15 = expf(v14 - v5);
            unsigned int v16;
            v16 = v6 + 1u;
            float v17;
            v17 = v7 + v15;
            {
                unsigned int * tmp168 = v0;
                float * tmp169 = v1;
                unsigned int tmp170 = v2;
                unsigned int tmp171 = v3;
                unsigned int tmp172 = v4;
                float tmp173 = v5;
                unsigned int tmp174 = v16;
                float tmp175 = v17;
                v0 = tmp168;
                v1 = tmp169;
                v2 = tmp170;
                v3 = tmp171;
                v4 = tmp172;
                v5 = tmp173;
                v6 = tmp174;
                v7 = tmp175;
            }
            continue;
        }
    }
}
__device__ float mix_184(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, float v6, unsigned int v7, unsigned int v8, float v9){
    while (1) {
        bool v10;
        v10 = v8 > v4;
        if (v10){
            return v9;
        } else {
            unsigned int v11;
            v11 = att_at_179(v0);
            unsigned int v12;
            v12 = seq_of_169(v0);
            unsigned int v13;
            v13 = v3 * v12;
            unsigned int v14;
            v14 = v11 + v13;
            unsigned int v15;
            v15 = v14 + v8;
            float v16;
            v16 = cell_40(v1, v15);
            float v17;
            v17 = expf(v16 - v5);
            float v18;
            v18 = v17 / v6;
            unsigned int v19;
            v19 = vc_at_176(v0);
            unsigned int v20;
            v20 = cache_row_175(v0, v2, v8);
            unsigned int v21;
            v21 = v19 + v20;
            unsigned int v22;
            v22 = v21 + v7;
            float v23;
            v23 = cell_40(v1, v22);
            unsigned int v24;
            v24 = v8 + 1u;
            float v25;
            v25 = fmaf(v18, v23, v9);
            {
                unsigned int * tmp176 = v0;
                float * tmp177 = v1;
                unsigned int tmp178 = v2;
                unsigned int tmp179 = v3;
                unsigned int tmp180 = v4;
                float tmp181 = v5;
                float tmp182 = v6;
                unsigned int tmp183 = v7;
                unsigned int tmp184 = v24;
                float tmp185 = v25;
                v0 = tmp176;
                v1 = tmp177;
                v2 = tmp178;
                v3 = tmp179;
                v4 = tmp180;
                v5 = tmp181;
                v6 = tmp182;
                v7 = tmp183;
                v8 = tmp184;
                v9 = tmp185;
            }
            continue;
        }
    }
}
__device__ void attn_lane_177(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = hs_of_170(v0);
    unsigned int v6;
    v6 = v4 / v5;
    unsigned int v7;
    v7 = kv_mul_of_178(v0);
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
    v13 = att_at_179(v0);
    unsigned int v14;
    v14 = seq_of_169(v0);
    unsigned int v15;
    v15 = v6 * v14;
    unsigned int v16;
    v16 = v13 + v15;
    float v17;
    v17 = cell_40(v1, v16);
    float v18;
    v18 = max_score_182(v0, v1, v2, v6, v3, v12, v17);
    unsigned int v19;
    v19 = 0u;
    float v20;
    v20 = 0.0f;
    float v21;
    v21 = exp_sum_183(v0, v1, v2, v6, v3, v18, v19, v20);
    unsigned int v22;
    v22 = xb_at_171(v0);
    unsigned int v23;
    v23 = v22 + v4;
    unsigned int v24;
    v24 = 0u;
    float v25;
    v25 = 0.0f;
    float v26;
    v26 = mix_184(v0, v1, v2, v6, v3, v18, v21, v11, v24, v25);
    return put_13(v1, v23, v26);
}
__device__ float dot_warp_186(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7){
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
            v12 = weight_37(v0, v11);
            unsigned int v13;
            v13 = v5 + v6;
            float v14;
            v14 = cell_40(v1, v13);
            unsigned int v15;
            v15 = v6 + 32u;
            float v16;
            v16 = fmaf(v12, v14, v7);
            {
                unsigned int * tmp186 = v0;
                float * tmp187 = v1;
                unsigned int tmp188 = v2;
                unsigned int tmp189 = v3;
                unsigned int tmp190 = v4;
                unsigned int tmp191 = v5;
                unsigned int tmp192 = v15;
                float tmp193 = v16;
                v0 = tmp186;
                v1 = tmp187;
                v2 = tmp188;
                v3 = tmp189;
                v4 = tmp190;
                v5 = tmp191;
                v6 = tmp192;
                v7 = tmp193;
            }
            continue;
        }
    }
}
__device__ void warp_add_185(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = v5 / 32u;
    unsigned int v7;
    v7 = v5 % 32u;
    float v8;
    v8 = 0.0f;
    float v9;
    v9 = dot_warp_186(v0, v1, v2, v6, v3, v4, v7, v8);
    float v10;
    v10 = warp_sum_55(v9);
    bool v11;
    v11 = v7 == 0u;
    if (v11){
        unsigned int v12;
        v12 = x_at_56();
        unsigned int v13;
        v13 = v12 + v6;
        unsigned int v14;
        v14 = x_at_56();
        unsigned int v15;
        v15 = v14 + v6;
        float v16;
        v16 = cell_40(v1, v15);
        float v17;
        v17 = v16 + v10;
        return put_13(v1, v13, v17);
    } else {
        return ;
    }
}
__device__ unsigned int hb_at_188(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_149(v0);
    unsigned int v2;
    v2 = 3u * v1;
    return v2;
}
__device__ void ffn_warp_187(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = dim_of_149(v0);
    unsigned int v5;
    v5 = hidden_of_168(v0);
    unsigned int v6;
    v6 = v3 / 32u;
    unsigned int v7;
    v7 = v3 % 32u;
    unsigned int v8;
    v8 = w1_base_163(v0);
    unsigned int v9;
    v9 = v2 * v4;
    unsigned int v10;
    v10 = v9 * v5;
    unsigned int v11;
    v11 = v8 + v10;
    unsigned int v12;
    v12 = xb_at_171(v0);
    float v13;
    v13 = 0.0f;
    float v14;
    v14 = dot_warp_186(v0, v1, v11, v6, v4, v12, v7, v13);
    float v15;
    v15 = warp_sum_55(v14);
    unsigned int v16;
    v16 = w3_base_161(v0);
    unsigned int v17;
    v17 = v16 + v10;
    unsigned int v18;
    v18 = xb_at_171(v0);
    float v19;
    v19 = 0.0f;
    float v20;
    v20 = dot_warp_186(v0, v1, v17, v6, v4, v18, v7, v19);
    float v21;
    v21 = warp_sum_55(v20);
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
        v28 = hb_at_188(v0);
        unsigned int v29;
        v29 = v28 + v6;
        float v30;
        v30 = v26 * v21;
        return put_13(v1, v29, v30);
    } else {
        return ;
    }
}
__device__ void cls_warp_189(unsigned int * v0, float * v1, unsigned int v2){
    unsigned int v3;
    v3 = v2 / 32u;
    unsigned int v4;
    v4 = v2 % 32u;
    unsigned int v5;
    v5 = 7u;
    unsigned int v6;
    v6 = dim_of_149(v0);
    unsigned int v7;
    v7 = xb_at_171(v0);
    float v8;
    v8 = 0.0f;
    float v9;
    v9 = dot_warp_186(v0, v1, v5, v3, v6, v7, v4, v8);
    float v10;
    v10 = warp_sum_55(v9);
    bool v11;
    v11 = v4 == 0u;
    if (v11){
        unsigned int v12;
        v12 = logits_at_174(v0);
        unsigned int v13;
        v13 = v12 + v3;
        return put_13(v1, v13, v10);
    } else {
        return ;
    }
}
__device__ float sum_squares_191(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, float v4){
    while (1) {
        unsigned int v5;
        v5 = dim_of_149(v0);
        bool v6;
        v6 = v3 == v5;
        if (v6){
            return v4;
        } else {
            unsigned int v7;
            v7 = v2 + v3;
            float v8;
            v8 = cell_40(v1, v7);
            unsigned int v9;
            v9 = v3 + 1u;
            float v10;
            v10 = fmaf(v8, v8, v4);
            {
                unsigned int * tmp194 = v0;
                float * tmp195 = v1;
                unsigned int tmp196 = v2;
                unsigned int tmp197 = v9;
                float tmp198 = v10;
                v0 = tmp194;
                v1 = tmp195;
                v2 = tmp196;
                v3 = tmp197;
                v4 = tmp198;
            }
            continue;
        }
    }
}
__device__ float norm_row_190(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = dim_of_149(v0);
    unsigned int v5;
    v5 = x_at_56();
    unsigned int v6;
    v6 = 0u;
    float v7;
    v7 = 0.0f;
    float v8;
    v8 = sum_squares_191(v0, v1, v5, v6, v7);
    float v9;
    v9 = v8 / (float)v4;
    float v10;
    v10 = v9 + 1E-05f;
    float v11;
    v11 = 1.0f / sqrtf(v10);
    unsigned int v12;
    v12 = v2 + v3;
    float v13;
    v13 = weight_37(v0, v12);
    unsigned int v14;
    v14 = x_at_56();
    unsigned int v15;
    v15 = v14 + v3;
    float v16;
    v16 = cell_40(v1, v15);
    float v17;
    v17 = v11 * v16;
    float v18;
    v18 = v13 * v17;
    return v18;
}
__device__ unsigned int token_before_192(unsigned int * v0, float * v1, unsigned int v2){
    bool v3;
    v3 = v2 == 0u;
    if (v3){
        return 1u;
    } else {
        unsigned int v4;
        v4 = toks_at_181(v0);
        unsigned int v5;
        v5 = v4 + v2;
        unsigned int v6;
        v6 = v5 - 1u;
        float v7;
        v7 = cell_40(v1, v6);
        unsigned int v8;
        v8 = (unsigned int)v7;
        return v8;
    }
}
__device__ unsigned int argmax_range_193(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    while (1) {
        bool v5;
        v5 = v2 >= v3;
        if (v5){
            return v4;
        } else {
            unsigned int v6;
            v6 = v2 + 1u;
            unsigned int v7;
            v7 = logits_at_174(v0);
            unsigned int v8;
            v8 = v7 + v2;
            float v9;
            v9 = cell_40(v1, v8);
            unsigned int v10;
            v10 = logits_at_174(v0);
            unsigned int v11;
            v11 = v10 + v4;
            float v12;
            v12 = cell_40(v1, v11);
            bool v13;
            v13 = v9 > v12;
            unsigned int v14;
            if (v13){
                v14 = v2;
            } else {
                v14 = v4;
            }
            {
                unsigned int * tmp199 = v0;
                float * tmp200 = v1;
                unsigned int tmp201 = v6;
                unsigned int tmp202 = v3;
                unsigned int tmp203 = v14;
                v0 = tmp199;
                v1 = tmp200;
                v2 = tmp201;
                v3 = tmp202;
                v4 = tmp203;
            }
            continue;
        }
    }
}
__device__ unsigned int am_at_194(unsigned int * v0){
    unsigned int v1;
    v1 = att_at_179(v0);
    unsigned int v2;
    v2 = heads_of_152(v0);
    unsigned int v3;
    v3 = seq_of_169(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = v1 + v4;
    return v5;
}
__device__ unsigned int chunk_count_196(unsigned int * v0){
    unsigned int v1;
    v1 = vocab_of_156(v0);
    unsigned int v2;
    v2 = chunk_rows_63();
    unsigned int v3;
    v3 = v1 + v2;
    unsigned int v4;
    v4 = v3 - 1u;
    unsigned int v5;
    v5 = chunk_rows_63();
    unsigned int v6;
    v6 = v4 / v5;
    return v6;
}
__device__ unsigned int reduce_chunks_195(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3){
    while (1) {
        unsigned int v4;
        v4 = chunk_count_196(v0);
        bool v5;
        v5 = v2 >= v4;
        if (v5){
            return v3;
        } else {
            unsigned int v6;
            v6 = v2 + 1u;
            unsigned int v7;
            v7 = am_at_194(v0);
            unsigned int v8;
            v8 = 2u * v2;
            unsigned int v9;
            v9 = v7 + v8;
            float v10;
            v10 = cell_40(v1, v9);
            unsigned int v11;
            v11 = am_at_194(v0);
            unsigned int v12;
            v12 = 2u * v3;
            unsigned int v13;
            v13 = v11 + v12;
            float v14;
            v14 = cell_40(v1, v13);
            bool v15;
            v15 = v10 > v14;
            unsigned int v16;
            if (v15){
                v16 = v2;
            } else {
                v16 = v3;
            }
            {
                unsigned int * tmp204 = v0;
                float * tmp205 = v1;
                unsigned int tmp206 = v6;
                unsigned int tmp207 = v16;
                v0 = tmp204;
                v1 = tmp205;
                v2 = tmp206;
                v3 = tmp207;
            }
            continue;
        }
    }
}
__device__ float score_197(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        unsigned int v7;
        v7 = hs_of_170(v0);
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
            v12 = q_at_153(v0);
            unsigned int v13;
            v13 = v3 * v7;
            unsigned int v14;
            v14 = v12 + v13;
            unsigned int v15;
            v15 = v14 + v5;
            float v16;
            v16 = cell_40(v1, v15);
            unsigned int v17;
            v17 = kc_at_173(v0);
            unsigned int v18;
            v18 = cache_row_175(v0, v2, v4);
            unsigned int v19;
            v19 = v17 + v18;
            unsigned int v20;
            v20 = kv_mul_of_178(v0);
            unsigned int v21;
            v21 = v3 / v20;
            unsigned int v22;
            v22 = v21 * v7;
            unsigned int v23;
            v23 = v19 + v22;
            unsigned int v24;
            v24 = v23 + v5;
            float v25;
            v25 = cell_40(v1, v24);
            unsigned int v26;
            v26 = v5 + 1u;
            float v27;
            v27 = fmaf(v16, v25, v6);
            {
                unsigned int * tmp208 = v0;
                float * tmp209 = v1;
                unsigned int tmp210 = v2;
                unsigned int tmp211 = v3;
                unsigned int tmp212 = v4;
                unsigned int tmp213 = v26;
                float tmp214 = v27;
                v0 = tmp208;
                v1 = tmp209;
                v2 = tmp210;
                v3 = tmp211;
                v4 = tmp212;
                v5 = tmp213;
                v6 = tmp214;
            }
            continue;
        }
    }
}
__device__ void stage_lane_147(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = dim_of_149(v0);
    unsigned int v7;
    v7 = hidden_of_168(v0);
    bool v8;
    v8 = v2 == 0u;
    if (v8){
        unsigned int v9;
        v9 = xb_at_171(v0);
        unsigned int v10;
        v10 = v9 + v5;
        unsigned int v11;
        v11 = rms_base_155(v0);
        unsigned int v12;
        v12 = v3 * v6;
        unsigned int v13;
        v13 = v11 + v12;
        float v14;
        v14 = norm_row_190(v0, v1, v13, v5);
        return put_13(v1, v10, v14);
    } else {
        bool v15;
        v15 = v2 == 1u;
        if (v15){
            return qkv_lane_148(v0, v1, v3, v4, v5);
        } else {
            bool v16;
            v16 = v2 == 2u;
            if (v16){
                return attn_lane_177(v0, v1, v3, v4, v5);
            } else {
                bool v17;
                v17 = v2 == 3u;
                if (v17){
                    unsigned int v18;
                    v18 = wo_base_165(v0);
                    unsigned int v19;
                    v19 = v3 * v6;
                    unsigned int v20;
                    v20 = v19 * v6;
                    unsigned int v21;
                    v21 = v18 + v20;
                    unsigned int v22;
                    v22 = xb_at_171(v0);
                    return warp_add_185(v0, v1, v21, v6, v22, v5);
                } else {
                    bool v23;
                    v23 = v2 == 4u;
                    if (v23){
                        unsigned int v24;
                        v24 = xb_at_171(v0);
                        unsigned int v25;
                        v25 = v24 + v5;
                        unsigned int v26;
                        v26 = ffn_rms_base_164(v0);
                        unsigned int v27;
                        v27 = v3 * v6;
                        unsigned int v28;
                        v28 = v26 + v27;
                        float v29;
                        v29 = norm_row_190(v0, v1, v28, v5);
                        return put_13(v1, v25, v29);
                    } else {
                        bool v30;
                        v30 = v2 == 5u;
                        if (v30){
                            return ffn_warp_187(v0, v1, v3, v5);
                        } else {
                            bool v31;
                            v31 = v2 == 6u;
                            if (v31){
                                unsigned int v32;
                                v32 = w2_base_162(v0);
                                unsigned int v33;
                                v33 = v3 * v6;
                                unsigned int v34;
                                v34 = v33 * v7;
                                unsigned int v35;
                                v35 = v32 + v34;
                                unsigned int v36;
                                v36 = hb_at_188(v0);
                                return warp_add_185(v0, v1, v35, v7, v36, v5);
                            } else {
                                bool v37;
                                v37 = v2 == 7u;
                                if (v37){
                                    unsigned int v38;
                                    v38 = xb_at_171(v0);
                                    unsigned int v39;
                                    v39 = v38 + v5;
                                    unsigned int v40;
                                    v40 = final_rms_base_160(v0);
                                    float v41;
                                    v41 = norm_row_190(v0, v1, v40, v5);
                                    return put_13(v1, v39, v41);
                                } else {
                                    bool v42;
                                    v42 = v2 == 8u;
                                    if (v42){
                                        return cls_warp_189(v0, v1, v5);
                                    } else {
                                        bool v43;
                                        v43 = v2 == 9u;
                                        if (v43){
                                            unsigned int v44;
                                            v44 = x_at_56();
                                            unsigned int v45;
                                            v45 = v44 + v5;
                                            unsigned int v46;
                                            v46 = token_before_192(v0, v1, v4);
                                            unsigned int v47;
                                            v47 = v46 * v6;
                                            unsigned int v48;
                                            v48 = 7u + v47;
                                            unsigned int v49;
                                            v49 = v48 + v5;
                                            float v50;
                                            v50 = weight_37(v0, v49);
                                            return put_13(v1, v45, v50);
                                        } else {
                                            bool v51;
                                            v51 = v2 == 10u;
                                            if (v51){
                                                unsigned int v52;
                                                v52 = chunk_rows_63();
                                                unsigned int v53;
                                                v53 = v5 * v52;
                                                unsigned int v54;
                                                v54 = chunk_rows_63();
                                                unsigned int v55;
                                                v55 = v53 + v54;
                                                unsigned int v56;
                                                v56 = vocab_of_156(v0);
                                                bool v57;
                                                v57 = v55 < v56;
                                                unsigned int v59;
                                                if (v57){
                                                    v59 = v55;
                                                } else {
                                                    v59 = vocab_of_156(v0);
                                                }
                                                unsigned int v60;
                                                v60 = v53 + 1u;
                                                unsigned int v61;
                                                v61 = argmax_range_193(v0, v1, v60, v59, v53);
                                                unsigned int v62;
                                                v62 = am_at_194(v0);
                                                unsigned int v63;
                                                v63 = 2u * v5;
                                                unsigned int v64;
                                                v64 = v62 + v63;
                                                unsigned int v65;
                                                v65 = logits_at_174(v0);
                                                unsigned int v66;
                                                v66 = v65 + v61;
                                                float v67;
                                                v67 = cell_40(v1, v66);
                                                put_13(v1, v64, v67);
                                                unsigned int v68;
                                                v68 = am_at_194(v0);
                                                unsigned int v69;
                                                v69 = v68 + v63;
                                                unsigned int v70;
                                                v70 = v69 + 1u;
                                                float v71;
                                                v71 = (float)v61;
                                                return put_13(v1, v70, v71);
                                            } else {
                                                bool v72;
                                                v72 = v2 == 11u;
                                                if (v72){
                                                    unsigned int v73;
                                                    v73 = saved_at_180(v0);
                                                    unsigned int v74;
                                                    v74 = v73 + v5;
                                                    unsigned int v75;
                                                    v75 = logits_at_174(v0);
                                                    unsigned int v76;
                                                    v76 = v75 + v5;
                                                    float v77;
                                                    v77 = cell_40(v1, v76);
                                                    return put_13(v1, v74, v77);
                                                } else {
                                                    bool v78;
                                                    v78 = v2 == 13u;
                                                    if (v78){
                                                        unsigned int v79;
                                                        v79 = 1u;
                                                        unsigned int v80;
                                                        v80 = 0u;
                                                        unsigned int v81;
                                                        v81 = reduce_chunks_195(v0, v1, v79, v80);
                                                        unsigned int v82;
                                                        v82 = toks_at_181(v0);
                                                        unsigned int v83;
                                                        v83 = v82 + v4;
                                                        unsigned int v84;
                                                        v84 = am_at_194(v0);
                                                        unsigned int v85;
                                                        v85 = 2u * v81;
                                                        unsigned int v86;
                                                        v86 = v84 + v85;
                                                        unsigned int v87;
                                                        v87 = v86 + 1u;
                                                        float v88;
                                                        v88 = cell_40(v1, v87);
                                                        return put_13(v1, v83, v88);
                                                    } else {
                                                        unsigned int v89;
                                                        v89 = v4 + 1u;
                                                        unsigned int v90;
                                                        v90 = v5 / v89;
                                                        unsigned int v91;
                                                        v91 = v5 % v89;
                                                        unsigned int v92;
                                                        v92 = att_at_179(v0);
                                                        unsigned int v93;
                                                        v93 = seq_of_169(v0);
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
                                                        v99 = score_197(v0, v1, v3, v90, v91, v97, v98);
                                                        return put_13(v1, v96, v99);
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
__device__ void lane_body_146(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = threadIdx.x + blockIdx.x * blockDim.x;
    bool v7;
    v7 = v6 < v5;
    if (v7){
        return stage_lane_147(v1, v0, v2, v3, v4, v6);
    } else {
        return ;
    }
}
extern "C" __global__ void cuda_device_entry0(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5) {
    spiral_arena_enter();
    return lane_body_11(v0, v1, v2, v3, v4, v5);
}
extern "C" __global__ void cuda_device_entry1(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5) {
    spiral_arena_enter();
    return lane_body_82(v0, v1, v2, v3, v4, v5);
}
extern "C" __global__ void cuda_device_entry2(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5) {
    spiral_arena_enter();
    return lane_body_146(v0, v1, v2, v3, v4, v5);
}
unsigned int dim_of_3(unsigned int * v0){
    return 288u;
}
unsigned int hidden_of_4(unsigned int * v0){
    return 768u;
}
unsigned int layers_of_5(unsigned int * v0){
    return 6u;
}
unsigned int vocab_of_6(unsigned int * v0){
    return 32000u;
}
unsigned int kv_heads_of_8(unsigned int * v0){
    return 6u;
}
unsigned int heads_of_9(unsigned int * v0){
    return 6u;
}
unsigned int kv_dim_of_7(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_3(v0);
    unsigned int v2;
    v2 = kv_heads_of_8(v0);
    unsigned int v3;
    v3 = v1 * v2;
    unsigned int v4;
    v4 = heads_of_9(v0);
    unsigned int v5;
    v5 = v3 / v4;
    return v5;
}
void launch_10(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    auto kernel = cuda_device_entry0;
    cudaLaunchConfig_t v6 = {0};
    v6.gridDim = (v5 + 63) / 64;
    v6.blockDim = 64;
    v6.stream = spiral_stream;
    cudaError_t v7;
    v7 = cudaLaunchKernelEx(&v6, kernel, v0, v1, v2, v3, v4, v5);
    if (v7) { printf("cuda_forward launch %s", cudaGetErrorString(v7)); putchar(10); exit(7); };
    return ;
}
void layer_loop_69(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7){
    while (1) {
        bool v8;
        v8 = v5 == v6;
        if (v8){
            return ;
        } else {
            unsigned int v9;
            v9 = 0u;
            launch_10(v0, v1, v9, v5, v7, v2);
            unsigned int v10;
            v10 = 1u;
            unsigned int v11;
            v11 = 2u * v4;
            unsigned int v12;
            v12 = v2 + v11;
            launch_10(v0, v1, v10, v5, v7, v12);
            unsigned int v13;
            v13 = heads_of_9(v1);
            unsigned int v14;
            v14 = 12u;
            unsigned int v15;
            v15 = v7 + 1u;
            unsigned int v16;
            v16 = v13 * v15;
            launch_10(v0, v1, v14, v5, v7, v16);
            unsigned int v17;
            v17 = 2u;
            launch_10(v0, v1, v17, v5, v7, v2);
            unsigned int v18;
            v18 = 3u;
            unsigned int v19;
            v19 = v2 * 32u;
            launch_10(v0, v1, v18, v5, v7, v19);
            unsigned int v20;
            v20 = 4u;
            launch_10(v0, v1, v20, v5, v7, v2);
            unsigned int v21;
            v21 = 5u;
            unsigned int v22;
            v22 = v3 * 32u;
            launch_10(v0, v1, v21, v5, v7, v22);
            unsigned int v23;
            v23 = 6u;
            launch_10(v0, v1, v23, v5, v7, v19);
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
void pos_loop_2(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    while (1) {
        bool v5;
        v5 = v2 == v3;
        if (v5){
            return ;
        } else {
            unsigned int v6;
            v6 = dim_of_3(v1);
            unsigned int v7;
            v7 = hidden_of_4(v1);
            unsigned int v8;
            v8 = layers_of_5(v1);
            unsigned int v9;
            v9 = vocab_of_6(v1);
            unsigned int v10;
            v10 = kv_dim_of_7(v1);
            unsigned int v11;
            v11 = 9u;
            unsigned int v12;
            v12 = 0u;
            launch_10(v0, v1, v11, v12, v2, v6);
            unsigned int v13;
            v13 = 0u;
            layer_loop_69(v0, v1, v6, v7, v10, v13, v8, v2);
            unsigned int v14;
            v14 = 7u;
            unsigned int v15;
            v15 = 0u;
            launch_10(v0, v1, v14, v15, v2, v6);
            unsigned int v16;
            v16 = 8u;
            unsigned int v17;
            v17 = 0u;
            unsigned int v18;
            v18 = v9 * 32u;
            launch_10(v0, v1, v16, v17, v2, v18);
            bool v19;
            v19 = v2 == 0u;
            if (v19){
                unsigned int v20;
                v20 = 11u;
                unsigned int v21;
                v21 = 0u;
                launch_10(v0, v1, v20, v21, v2, v9);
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
            launch_10(v0, v1, v22, v23, v2, v25);
            unsigned int v26;
            v26 = 13u;
            unsigned int v27;
            v27 = 0u;
            unsigned int v28;
            v28 = 1u;
            launch_10(v0, v1, v26, v27, v2, v28);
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
unsigned int word_70(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = v0[v1];
    return v2;
}
unsigned int seq_of_71(unsigned int * v0){
    return 256u;
}
void decode_1(float * v0, unsigned int * v1, unsigned int v2){
    unsigned int v3;
    v3 = 1u;
    unsigned int v4;
    v4 = word_70(v1, v3);
    unsigned int v5;
    v5 = hidden_of_4(v1);
    bool v6;
    v6 = v4 == v5;
    bool v11;
    if (v6){
        unsigned int v7;
        v7 = 2u;
        unsigned int v8;
        v8 = word_70(v1, v7);
        unsigned int v9;
        v9 = layers_of_5(v1);
        bool v10;
        v10 = v8 == v9;
        v11 = v10;
    } else {
        v11 = false;
    }
    bool v16;
    if (v11){
        unsigned int v12;
        v12 = 3u;
        unsigned int v13;
        v13 = word_70(v1, v12);
        unsigned int v14;
        v14 = heads_of_9(v1);
        bool v15;
        v15 = v13 == v14;
        v16 = v15;
    } else {
        v16 = false;
    }
    bool v21;
    if (v16){
        unsigned int v17;
        v17 = 4u;
        unsigned int v18;
        v18 = word_70(v1, v17);
        unsigned int v19;
        v19 = kv_heads_of_8(v1);
        bool v20;
        v20 = v18 == v19;
        v21 = v20;
    } else {
        v21 = false;
    }
    bool v26;
    if (v21){
        unsigned int v22;
        v22 = 5u;
        unsigned int v23;
        v23 = word_70(v1, v22);
        unsigned int v24;
        v24 = vocab_of_6(v1);
        bool v25;
        v25 = v23 == v24;
        v26 = v25;
    } else {
        v26 = false;
    }
    bool v31;
    if (v26){
        unsigned int v27;
        v27 = 6u;
        unsigned int v28;
        v28 = word_70(v1, v27);
        unsigned int v29;
        v29 = seq_of_71(v1);
        bool v30;
        v30 = v28 == v29;
        v31 = v30;
    } else {
        v31 = false;
    }
    if (v31){
        unsigned int v32;
        v32 = 0u;
        unsigned int v33;
        v33 = 1u;
        return pos_loop_2(v0, v1, v32, v2, v33);
    } else {
        printf("model header does not fit its shape"); putchar(10); exit(10);
        return ;
    }
}
unsigned int dim_of_74(unsigned int * v0){
    return 512u;
}
unsigned int hidden_of_75(unsigned int * v0){
    return 1376u;
}
unsigned int layers_of_76(unsigned int * v0){
    return 8u;
}
unsigned int vocab_of_77(unsigned int * v0){
    return 32000u;
}
unsigned int kv_heads_of_79(unsigned int * v0){
    return 8u;
}
unsigned int heads_of_80(unsigned int * v0){
    return 8u;
}
unsigned int kv_dim_of_78(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_74(v0);
    unsigned int v2;
    v2 = kv_heads_of_79(v0);
    unsigned int v3;
    v3 = v1 * v2;
    unsigned int v4;
    v4 = heads_of_80(v0);
    unsigned int v5;
    v5 = v3 / v4;
    return v5;
}
void launch_81(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    auto kernel = cuda_device_entry1;
    cudaLaunchConfig_t v6 = {0};
    v6.gridDim = (v5 + 63) / 64;
    v6.blockDim = 64;
    v6.stream = spiral_stream;
    cudaError_t v7;
    v7 = cudaLaunchKernelEx(&v6, kernel, v0, v1, v2, v3, v4, v5);
    if (v7) { printf("cuda_forward launch %s", cudaGetErrorString(v7)); putchar(10); exit(7); };
    return ;
}
void layer_loop_134(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7){
    while (1) {
        bool v8;
        v8 = v5 == v6;
        if (v8){
            return ;
        } else {
            unsigned int v9;
            v9 = 0u;
            launch_81(v0, v1, v9, v5, v7, v2);
            unsigned int v10;
            v10 = 1u;
            unsigned int v11;
            v11 = 2u * v4;
            unsigned int v12;
            v12 = v2 + v11;
            launch_81(v0, v1, v10, v5, v7, v12);
            unsigned int v13;
            v13 = heads_of_80(v1);
            unsigned int v14;
            v14 = 12u;
            unsigned int v15;
            v15 = v7 + 1u;
            unsigned int v16;
            v16 = v13 * v15;
            launch_81(v0, v1, v14, v5, v7, v16);
            unsigned int v17;
            v17 = 2u;
            launch_81(v0, v1, v17, v5, v7, v2);
            unsigned int v18;
            v18 = 3u;
            unsigned int v19;
            v19 = v2 * 32u;
            launch_81(v0, v1, v18, v5, v7, v19);
            unsigned int v20;
            v20 = 4u;
            launch_81(v0, v1, v20, v5, v7, v2);
            unsigned int v21;
            v21 = 5u;
            unsigned int v22;
            v22 = v3 * 32u;
            launch_81(v0, v1, v21, v5, v7, v22);
            unsigned int v23;
            v23 = 6u;
            launch_81(v0, v1, v23, v5, v7, v19);
            unsigned int v24;
            v24 = v5 + 1u;
            {
                float * tmp139 = v0;
                unsigned int * tmp140 = v1;
                unsigned int tmp141 = v2;
                unsigned int tmp142 = v3;
                unsigned int tmp143 = v4;
                unsigned int tmp144 = v24;
                unsigned int tmp145 = v6;
                unsigned int tmp146 = v7;
                v0 = tmp139;
                v1 = tmp140;
                v2 = tmp141;
                v3 = tmp142;
                v4 = tmp143;
                v5 = tmp144;
                v6 = tmp145;
                v7 = tmp146;
            }
            continue;
        }
    }
}
void pos_loop_73(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    while (1) {
        bool v5;
        v5 = v2 == v3;
        if (v5){
            return ;
        } else {
            unsigned int v6;
            v6 = dim_of_74(v1);
            unsigned int v7;
            v7 = hidden_of_75(v1);
            unsigned int v8;
            v8 = layers_of_76(v1);
            unsigned int v9;
            v9 = vocab_of_77(v1);
            unsigned int v10;
            v10 = kv_dim_of_78(v1);
            unsigned int v11;
            v11 = 9u;
            unsigned int v12;
            v12 = 0u;
            launch_81(v0, v1, v11, v12, v2, v6);
            unsigned int v13;
            v13 = 0u;
            layer_loop_134(v0, v1, v6, v7, v10, v13, v8, v2);
            unsigned int v14;
            v14 = 7u;
            unsigned int v15;
            v15 = 0u;
            launch_81(v0, v1, v14, v15, v2, v6);
            unsigned int v16;
            v16 = 8u;
            unsigned int v17;
            v17 = 0u;
            unsigned int v18;
            v18 = v9 * 32u;
            launch_81(v0, v1, v16, v17, v2, v18);
            bool v19;
            v19 = v2 == 0u;
            if (v19){
                unsigned int v20;
                v20 = 11u;
                unsigned int v21;
                v21 = 0u;
                launch_81(v0, v1, v20, v21, v2, v9);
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
            launch_81(v0, v1, v22, v23, v2, v25);
            unsigned int v26;
            v26 = 13u;
            unsigned int v27;
            v27 = 0u;
            unsigned int v28;
            v28 = 1u;
            launch_81(v0, v1, v26, v27, v2, v28);
            unsigned int v29;
            v29 = v2 + 1u;
            {
                float * tmp147 = v0;
                unsigned int * tmp148 = v1;
                unsigned int tmp149 = v29;
                unsigned int tmp150 = v3;
                unsigned int tmp151 = v4;
                v0 = tmp147;
                v1 = tmp148;
                v2 = tmp149;
                v3 = tmp150;
                v4 = tmp151;
            }
            continue;
        }
    }
}
unsigned int seq_of_135(unsigned int * v0){
    return 1024u;
}
void decode_72(float * v0, unsigned int * v1, unsigned int v2){
    unsigned int v3;
    v3 = 1u;
    unsigned int v4;
    v4 = word_70(v1, v3);
    unsigned int v5;
    v5 = hidden_of_75(v1);
    bool v6;
    v6 = v4 == v5;
    bool v11;
    if (v6){
        unsigned int v7;
        v7 = 2u;
        unsigned int v8;
        v8 = word_70(v1, v7);
        unsigned int v9;
        v9 = layers_of_76(v1);
        bool v10;
        v10 = v8 == v9;
        v11 = v10;
    } else {
        v11 = false;
    }
    bool v16;
    if (v11){
        unsigned int v12;
        v12 = 3u;
        unsigned int v13;
        v13 = word_70(v1, v12);
        unsigned int v14;
        v14 = heads_of_80(v1);
        bool v15;
        v15 = v13 == v14;
        v16 = v15;
    } else {
        v16 = false;
    }
    bool v21;
    if (v16){
        unsigned int v17;
        v17 = 4u;
        unsigned int v18;
        v18 = word_70(v1, v17);
        unsigned int v19;
        v19 = kv_heads_of_79(v1);
        bool v20;
        v20 = v18 == v19;
        v21 = v20;
    } else {
        v21 = false;
    }
    bool v26;
    if (v21){
        unsigned int v22;
        v22 = 5u;
        unsigned int v23;
        v23 = word_70(v1, v22);
        unsigned int v24;
        v24 = vocab_of_77(v1);
        bool v25;
        v25 = v23 == v24;
        v26 = v25;
    } else {
        v26 = false;
    }
    bool v31;
    if (v26){
        unsigned int v27;
        v27 = 6u;
        unsigned int v28;
        v28 = word_70(v1, v27);
        unsigned int v29;
        v29 = seq_of_135(v1);
        bool v30;
        v30 = v28 == v29;
        v31 = v30;
    } else {
        v31 = false;
    }
    if (v31){
        unsigned int v32;
        v32 = 0u;
        unsigned int v33;
        v33 = 1u;
        return pos_loop_73(v0, v1, v32, v2, v33);
    } else {
        printf("model header does not fit its shape"); putchar(10); exit(10);
        return ;
    }
}
unsigned int dim_of_138(unsigned int * v0){
    return 768u;
}
unsigned int hidden_of_139(unsigned int * v0){
    return 2048u;
}
unsigned int layers_of_140(unsigned int * v0){
    return 12u;
}
unsigned int vocab_of_141(unsigned int * v0){
    return 32000u;
}
unsigned int kv_heads_of_143(unsigned int * v0){
    return 12u;
}
unsigned int heads_of_144(unsigned int * v0){
    return 12u;
}
unsigned int kv_dim_of_142(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_138(v0);
    unsigned int v2;
    v2 = kv_heads_of_143(v0);
    unsigned int v3;
    v3 = v1 * v2;
    unsigned int v4;
    v4 = heads_of_144(v0);
    unsigned int v5;
    v5 = v3 / v4;
    return v5;
}
void launch_145(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5){
    auto kernel = cuda_device_entry2;
    cudaLaunchConfig_t v6 = {0};
    v6.gridDim = (v5 + 63) / 64;
    v6.blockDim = 64;
    v6.stream = spiral_stream;
    cudaError_t v7;
    v7 = cudaLaunchKernelEx(&v6, kernel, v0, v1, v2, v3, v4, v5);
    if (v7) { printf("cuda_forward launch %s", cudaGetErrorString(v7)); putchar(10); exit(7); };
    return ;
}
void layer_loop_198(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7){
    while (1) {
        bool v8;
        v8 = v5 == v6;
        if (v8){
            return ;
        } else {
            unsigned int v9;
            v9 = 0u;
            launch_145(v0, v1, v9, v5, v7, v2);
            unsigned int v10;
            v10 = 1u;
            unsigned int v11;
            v11 = 2u * v4;
            unsigned int v12;
            v12 = v2 + v11;
            launch_145(v0, v1, v10, v5, v7, v12);
            unsigned int v13;
            v13 = heads_of_144(v1);
            unsigned int v14;
            v14 = 12u;
            unsigned int v15;
            v15 = v7 + 1u;
            unsigned int v16;
            v16 = v13 * v15;
            launch_145(v0, v1, v14, v5, v7, v16);
            unsigned int v17;
            v17 = 2u;
            launch_145(v0, v1, v17, v5, v7, v2);
            unsigned int v18;
            v18 = 3u;
            unsigned int v19;
            v19 = v2 * 32u;
            launch_145(v0, v1, v18, v5, v7, v19);
            unsigned int v20;
            v20 = 4u;
            launch_145(v0, v1, v20, v5, v7, v2);
            unsigned int v21;
            v21 = 5u;
            unsigned int v22;
            v22 = v3 * 32u;
            launch_145(v0, v1, v21, v5, v7, v22);
            unsigned int v23;
            v23 = 6u;
            launch_145(v0, v1, v23, v5, v7, v19);
            unsigned int v24;
            v24 = v5 + 1u;
            {
                float * tmp215 = v0;
                unsigned int * tmp216 = v1;
                unsigned int tmp217 = v2;
                unsigned int tmp218 = v3;
                unsigned int tmp219 = v4;
                unsigned int tmp220 = v24;
                unsigned int tmp221 = v6;
                unsigned int tmp222 = v7;
                v0 = tmp215;
                v1 = tmp216;
                v2 = tmp217;
                v3 = tmp218;
                v4 = tmp219;
                v5 = tmp220;
                v6 = tmp221;
                v7 = tmp222;
            }
            continue;
        }
    }
}
void pos_loop_137(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    while (1) {
        bool v5;
        v5 = v2 == v3;
        if (v5){
            return ;
        } else {
            unsigned int v6;
            v6 = dim_of_138(v1);
            unsigned int v7;
            v7 = hidden_of_139(v1);
            unsigned int v8;
            v8 = layers_of_140(v1);
            unsigned int v9;
            v9 = vocab_of_141(v1);
            unsigned int v10;
            v10 = kv_dim_of_142(v1);
            unsigned int v11;
            v11 = 9u;
            unsigned int v12;
            v12 = 0u;
            launch_145(v0, v1, v11, v12, v2, v6);
            unsigned int v13;
            v13 = 0u;
            layer_loop_198(v0, v1, v6, v7, v10, v13, v8, v2);
            unsigned int v14;
            v14 = 7u;
            unsigned int v15;
            v15 = 0u;
            launch_145(v0, v1, v14, v15, v2, v6);
            unsigned int v16;
            v16 = 8u;
            unsigned int v17;
            v17 = 0u;
            unsigned int v18;
            v18 = v9 * 32u;
            launch_145(v0, v1, v16, v17, v2, v18);
            bool v19;
            v19 = v2 == 0u;
            if (v19){
                unsigned int v20;
                v20 = 11u;
                unsigned int v21;
                v21 = 0u;
                launch_145(v0, v1, v20, v21, v2, v9);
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
            launch_145(v0, v1, v22, v23, v2, v25);
            unsigned int v26;
            v26 = 13u;
            unsigned int v27;
            v27 = 0u;
            unsigned int v28;
            v28 = 1u;
            launch_145(v0, v1, v26, v27, v2, v28);
            unsigned int v29;
            v29 = v2 + 1u;
            {
                float * tmp223 = v0;
                unsigned int * tmp224 = v1;
                unsigned int tmp225 = v29;
                unsigned int tmp226 = v3;
                unsigned int tmp227 = v4;
                v0 = tmp223;
                v1 = tmp224;
                v2 = tmp225;
                v3 = tmp226;
                v4 = tmp227;
            }
            continue;
        }
    }
}
unsigned int seq_of_199(unsigned int * v0){
    return 1024u;
}
void decode_136(float * v0, unsigned int * v1, unsigned int v2){
    unsigned int v3;
    v3 = 1u;
    unsigned int v4;
    v4 = word_70(v1, v3);
    unsigned int v5;
    v5 = hidden_of_139(v1);
    bool v6;
    v6 = v4 == v5;
    bool v11;
    if (v6){
        unsigned int v7;
        v7 = 2u;
        unsigned int v8;
        v8 = word_70(v1, v7);
        unsigned int v9;
        v9 = layers_of_140(v1);
        bool v10;
        v10 = v8 == v9;
        v11 = v10;
    } else {
        v11 = false;
    }
    bool v16;
    if (v11){
        unsigned int v12;
        v12 = 3u;
        unsigned int v13;
        v13 = word_70(v1, v12);
        unsigned int v14;
        v14 = heads_of_144(v1);
        bool v15;
        v15 = v13 == v14;
        v16 = v15;
    } else {
        v16 = false;
    }
    bool v21;
    if (v16){
        unsigned int v17;
        v17 = 4u;
        unsigned int v18;
        v18 = word_70(v1, v17);
        unsigned int v19;
        v19 = kv_heads_of_143(v1);
        bool v20;
        v20 = v18 == v19;
        v21 = v20;
    } else {
        v21 = false;
    }
    bool v26;
    if (v21){
        unsigned int v22;
        v22 = 5u;
        unsigned int v23;
        v23 = word_70(v1, v22);
        unsigned int v24;
        v24 = vocab_of_141(v1);
        bool v25;
        v25 = v23 == v24;
        v26 = v25;
    } else {
        v26 = false;
    }
    bool v31;
    if (v26){
        unsigned int v27;
        v27 = 6u;
        unsigned int v28;
        v28 = word_70(v1, v27);
        unsigned int v29;
        v29 = seq_of_199(v1);
        bool v30;
        v30 = v28 == v29;
        v31 = v30;
    } else {
        v31 = false;
    }
    if (v31){
        unsigned int v32;
        v32 = 0u;
        unsigned int v33;
        v33 = 1u;
        return pos_loop_137(v0, v1, v32, v2, v33);
    } else {
        printf("model header does not fit its shape"); putchar(10); exit(10);
        return ;
    }
}
void dump_saved_from_200(float * v0, unsigned int v1, unsigned int v2, unsigned int v3){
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
                float * tmp228 = v0;
                unsigned int tmp229 = v1;
                unsigned int tmp230 = v2;
                unsigned int tmp231 = v7;
                v0 = tmp228;
                v1 = tmp229;
                v2 = tmp230;
                v3 = tmp231;
            }
            continue;
        }
    }
}
void dump_tokens_from_201(float * v0, unsigned int v1, unsigned int v2, unsigned int v3){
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
                float * tmp232 = v0;
                unsigned int tmp233 = v1;
                unsigned int tmp234 = v2;
                unsigned int tmp235 = v8;
                v0 = tmp232;
                v1 = tmp233;
                v2 = tmp234;
                v3 = tmp235;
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
    cudaEventCreate(&v43); cudaEventCreate(&v44);
    if (cudaStreamCreateWithFlags(&spiral_stream, cudaStreamNonBlocking)) exit(12); if (cudaStreamBeginCapture(spiral_stream, cudaStreamCaptureModeGlobal)) exit(12);
    unsigned int v45;
    v45 = v1[0];
    bool v46;
    v46 = v45 == 288u;
    if (v46){
        decode_1(v20, v1, v0);
    } else {
        bool v47;
        v47 = v45 == 512u;
        if (v47){
            decode_72(v20, v1, v0);
        } else {
            bool v48;
            v48 = v45 == 768u;
            if (v48){
                decode_136(v20, v1, v0);
            } else {
                printf("no shape for model dim %u", v45); putchar(10); exit(11);
            }
        }
    }
    cudaGraphExec_t v49;
    cudaGraph_t v50;
    v50 = [&]{ cudaGraph_t g; if (cudaStreamEndCapture(spiral_stream, &g)) exit(13); return g; }();
    { size_t nodes = 0; cudaGraphGetNodes(v50, NULL, &nodes); if (cudaGraphInstantiate(&v49, v50, 0)) exit(14); printf("graph_nodes %zu", nodes); putchar(10); };
    cudaEventRecord(v43, spiral_stream); if (cudaGraphLaunch(v49, spiral_stream)) exit(15);
    float v51;
    v51 = [&]{ float ms = 0; cudaEventRecord(v44, spiral_stream); cudaEventSynchronize(v44); cudaEventElapsedTime(&ms, v43, v44); return ms; }();
    printf("decode_ms %.3f tokens %u tok_per_s %.2f", v51, v0, v0 * 1000.0f / v51); putchar(10);
    cudaError_t v52;
    v52 = cudaDeviceSynchronize();
    int v53;
    v53 = v52;
    bool v54;
    v54 = v53 != 0;
    if (v54){
        const char * v55;
        v55 = cudaGetErrorString(v52);
        printf("cuda_forward sync %s", v55);
        putchar(10);
        exit(8);
    } else {
    }
    unsigned int v56;
    v56 = v1[6u];
    unsigned int v57;
    v57 = v19 + v56;
    unsigned int v58;
    v58 = v1[5u];
    unsigned int v59;
    v59 = 0u;
    dump_saved_from_200(v20, v57, v58, v59);
    unsigned int v60;
    v60 = 0u;
    dump_tokens_from_201(v20, v19, v0, v60);
    cudaFree(v20); cudaFree(v1);
    return ;
}
void cuda_host_entry0() {
    unsigned int v0;
    v0 = 20u;
    return run_forward_0(v0);
}
