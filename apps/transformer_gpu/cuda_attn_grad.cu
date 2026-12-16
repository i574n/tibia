#include "cuda_attn_grad.hpp"
__device__ float cell_8(float * v0, unsigned int v1){
    float v2;
    v2 = v0[v1];
    return v2;
}
__device__ void put_9(float * v0, unsigned int v1, float v2){
    v0[v1] = v2;
    return ;
}
__device__ void ds_fill_7(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4, float v5, float v6, unsigned int v7){
    while (1) {
        bool v8;
        v8 = v7 <= v4;
        if (v8){
            unsigned int v9;
            v9 = v4 * v3;
            unsigned int v10;
            v10 = v9 + v7;
            float v11;
            v11 = cell_8(v0, v10);
            float v12;
            v12 = cell_8(v1, v10);
            float v13;
            v13 = v12 - v5;
            float v14;
            v14 = v11 * v13;
            float v15;
            v15 = v14 * v6;
            put_9(v2, v10, v15);
            unsigned int v16;
            v16 = v7 + 1u;
            {
                float * tmp5 = v0;
                float * tmp6 = v1;
                float * tmp7 = v2;
                unsigned int tmp8 = v3;
                unsigned int tmp9 = v4;
                float tmp10 = v5;
                float tmp11 = v6;
                unsigned int tmp12 = v16;
                v0 = tmp5;
                v1 = tmp6;
                v2 = tmp7;
                v3 = tmp8;
                v4 = tmp9;
                v5 = tmp10;
                v6 = tmp11;
                v7 = tmp12;
            }
            continue;
        } else {
            return ;
        }
    }
}
__device__ float inverse_root_10(unsigned int v0){
    float v1;
    v1 = 1.0f / sqrtf((float)v0 * 1.0f);
    return v1;
}
__device__ float dot_from_12(float * v0, unsigned int v1, float * v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        bool v7;
        v7 = v5 >= v4;
        if (v7){
            return v6;
        } else {
            unsigned int v8;
            v8 = v5 + 1u;
            unsigned int v9;
            v9 = v1 + v5;
            float v10;
            v10 = cell_8(v0, v9);
            unsigned int v11;
            v11 = v3 + v5;
            float v12;
            v12 = cell_8(v2, v11);
            float v13;
            v13 = v10 * v12;
            float v14;
            v14 = v6 + v13;
            {
                float * tmp13 = v0;
                unsigned int tmp14 = v1;
                float * tmp15 = v2;
                unsigned int tmp16 = v3;
                unsigned int tmp17 = v4;
                unsigned int tmp18 = v8;
                float tmp19 = v14;
                v0 = tmp13;
                v1 = tmp14;
                v2 = tmp15;
                v3 = tmp16;
                v4 = tmp17;
                v5 = tmp18;
                v6 = tmp19;
            }
            continue;
        }
    }
}
__device__ void score_fill_11(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6, unsigned int v7){
    while (1) {
        bool v8;
        v8 = v7 <= v5;
        if (v8){
            unsigned int v9;
            v9 = v5 * v3;
            unsigned int v10;
            v10 = v9 + v7;
            unsigned int v11;
            v11 = v5 * v4;
            unsigned int v12;
            v12 = v7 * v4;
            unsigned int v13;
            v13 = 0u;
            float v14;
            v14 = 0.0f;
            float v15;
            v15 = dot_from_12(v0, v11, v1, v12, v4, v13, v14);
            float v16;
            v16 = v15 * v6;
            put_9(v2, v10, v16);
            unsigned int v17;
            v17 = v7 + 1u;
            {
                float * tmp20 = v0;
                float * tmp21 = v1;
                float * tmp22 = v2;
                unsigned int tmp23 = v3;
                unsigned int tmp24 = v4;
                unsigned int tmp25 = v5;
                float tmp26 = v6;
                unsigned int tmp27 = v17;
                v0 = tmp20;
                v1 = tmp21;
                v2 = tmp22;
                v3 = tmp23;
                v4 = tmp24;
                v5 = tmp25;
                v6 = tmp26;
                v7 = tmp27;
            }
            continue;
        } else {
            return ;
        }
    }
}
__device__ void divide_fill_14(float * v0, unsigned int v1, unsigned int v2, float v3, unsigned int v4){
    while (1) {
        bool v5;
        v5 = v4 <= v2;
        if (v5){
            unsigned int v6;
            v6 = v2 * v1;
            unsigned int v7;
            v7 = v6 + v4;
            float v8;
            v8 = cell_8(v0, v7);
            float v9;
            v9 = v8 / v3;
            put_9(v0, v7, v9);
            unsigned int v10;
            v10 = v4 + 1u;
            {
                float * tmp28 = v0;
                unsigned int tmp29 = v1;
                unsigned int tmp30 = v2;
                float tmp31 = v3;
                unsigned int tmp32 = v10;
                v0 = tmp28;
                v1 = tmp29;
                v2 = tmp30;
                v3 = tmp31;
                v4 = tmp32;
            }
            continue;
        } else {
            return ;
        }
    }
}
__device__ float row_max_15(float * v0, unsigned int v1, unsigned int v2, unsigned int v3, float v4){
    while (1) {
        bool v5;
        v5 = v3 <= v2;
        float v9;
        if (v5){
            unsigned int v6;
            v6 = v2 * v1;
            unsigned int v7;
            v7 = v6 + v3;
            v9 = cell_8(v0, v7);
        } else {
            v9 = v4;
        }
        bool v10;
        v10 = v3 > v2;
        if (v10){
            return v4;
        } else {
            unsigned int v11;
            v11 = v3 + 1u;
            bool v12;
            v12 = v9 > v4;
            float v13;
            if (v12){
                v13 = v9;
            } else {
                v13 = v4;
            }
            {
                float * tmp33 = v0;
                unsigned int tmp34 = v1;
                unsigned int tmp35 = v2;
                unsigned int tmp36 = v11;
                float tmp37 = v13;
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
__device__ float exp_fill_16(float * v0, unsigned int v1, unsigned int v2, float v3, unsigned int v4, float v5){
    while (1) {
        bool v6;
        v6 = v4 > v2;
        if (v6){
            return v5;
        } else {
            float v7;
            v7 = expf(v0[v2 * v1 + v4] - v3);
            unsigned int v8;
            v8 = v2 * v1;
            unsigned int v9;
            v9 = v8 + v4;
            put_9(v0, v9, v7);
            unsigned int v10;
            v10 = v4 + 1u;
            float v11;
            v11 = v5 + v7;
            {
                float * tmp38 = v0;
                unsigned int tmp39 = v1;
                unsigned int tmp40 = v2;
                float tmp41 = v3;
                unsigned int tmp42 = v10;
                float tmp43 = v11;
                v0 = tmp38;
                v1 = tmp39;
                v2 = tmp40;
                v3 = tmp41;
                v4 = tmp42;
                v5 = tmp43;
            }
            continue;
        }
    }
}
__device__ void softmax_row_13(float * v0, unsigned int v1, unsigned int v2){
    unsigned int v3;
    v3 = 1u;
    unsigned int v4;
    v4 = v2 * v1;
    float v5;
    v5 = cell_8(v0, v4);
    float v6;
    v6 = row_max_15(v0, v1, v2, v3, v5);
    unsigned int v7;
    v7 = 0u;
    float v8;
    v8 = 0.0f;
    float v9;
    v9 = exp_fill_16(v0, v1, v2, v6, v7, v8);
    unsigned int v10;
    v10 = 0u;
    return divide_fill_14(v0, v1, v2, v9, v10);
}
__device__ void dp_fill_17(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6){
    while (1) {
        bool v7;
        v7 = v6 <= v5;
        if (v7){
            unsigned int v8;
            v8 = v5 * v3;
            unsigned int v9;
            v9 = v8 + v6;
            unsigned int v10;
            v10 = v5 * v4;
            unsigned int v11;
            v11 = v6 * v4;
            unsigned int v12;
            v12 = 0u;
            float v13;
            v13 = 0.0f;
            float v14;
            v14 = dot_from_12(v0, v10, v1, v11, v4, v12, v13);
            put_9(v2, v9, v14);
            unsigned int v15;
            v15 = v6 + 1u;
            {
                float * tmp44 = v0;
                float * tmp45 = v1;
                float * tmp46 = v2;
                unsigned int tmp47 = v3;
                unsigned int tmp48 = v4;
                unsigned int tmp49 = v5;
                unsigned int tmp50 = v15;
                v0 = tmp44;
                v1 = tmp45;
                v2 = tmp46;
                v3 = tmp47;
                v4 = tmp48;
                v5 = tmp49;
                v6 = tmp50;
            }
            continue;
        } else {
            return ;
        }
    }
}
__device__ float inner_from_18(float * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5){
    while (1) {
        bool v6;
        v6 = v4 > v3;
        if (v6){
            return v5;
        } else {
            unsigned int v7;
            v7 = v4 + 1u;
            unsigned int v8;
            v8 = v3 * v2;
            unsigned int v9;
            v9 = v8 + v4;
            float v10;
            v10 = cell_8(v0, v9);
            float v11;
            v11 = cell_8(v1, v9);
            float v12;
            v12 = v10 * v11;
            float v13;
            v13 = v5 + v12;
            {
                float * tmp51 = v0;
                float * tmp52 = v1;
                unsigned int tmp53 = v2;
                unsigned int tmp54 = v3;
                unsigned int tmp55 = v7;
                float tmp56 = v13;
                v0 = tmp51;
                v1 = tmp52;
                v2 = tmp53;
                v3 = tmp54;
                v4 = tmp55;
                v5 = tmp56;
            }
            continue;
        }
    }
}
__device__ void row_lane_6(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, unsigned int v7, unsigned int v8){
    unsigned int v9;
    v9 = threadIdx.x + blockIdx.x * blockDim.x;
    bool v10;
    v10 = v9 < v7;
    if (v10){
        float v11;
        v11 = inverse_root_10(v8);
        unsigned int v12;
        v12 = 0u;
        score_fill_11(v0, v1, v4, v7, v8, v9, v11, v12);
        softmax_row_13(v4, v7, v9);
        unsigned int v13;
        v13 = 0u;
        dp_fill_17(v3, v2, v5, v7, v8, v9, v13);
        unsigned int v14;
        v14 = 0u;
        float v15;
        v15 = 0.0f;
        float v16;
        v16 = inner_from_18(v5, v4, v7, v9, v14, v15);
        unsigned int v17;
        v17 = 0u;
        return ds_fill_7(v4, v5, v6, v7, v9, v16, v11, v17);
    } else {
        return ;
    }
}
__device__ float dq_from_21(float * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7){
    while (1) {
        bool v8;
        v8 = v6 > v4;
        if (v8){
            return v7;
        } else {
            unsigned int v9;
            v9 = v6 + 1u;
            unsigned int v10;
            v10 = v4 * v2;
            unsigned int v11;
            v11 = v10 + v6;
            float v12;
            v12 = cell_8(v0, v11);
            unsigned int v13;
            v13 = v6 * v3;
            unsigned int v14;
            v14 = v13 + v5;
            float v15;
            v15 = cell_8(v1, v14);
            float v16;
            v16 = v12 * v15;
            float v17;
            v17 = v7 + v16;
            {
                float * tmp57 = v0;
                float * tmp58 = v1;
                unsigned int tmp59 = v2;
                unsigned int tmp60 = v3;
                unsigned int tmp61 = v4;
                unsigned int tmp62 = v5;
                unsigned int tmp63 = v9;
                float tmp64 = v17;
                v0 = tmp57;
                v1 = tmp58;
                v2 = tmp59;
                v3 = tmp60;
                v4 = tmp61;
                v5 = tmp62;
                v6 = tmp63;
                v7 = tmp64;
            }
            continue;
        }
    }
}
__device__ void dq_lane_20(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = threadIdx.x + blockIdx.x * blockDim.x;
    unsigned int v6;
    v6 = v3 * v4;
    bool v7;
    v7 = v5 < v6;
    if (v7){
        unsigned int v8;
        v8 = v5 / v4;
        unsigned int v9;
        v9 = v5 % v4;
        unsigned int v10;
        v10 = 0u;
        float v11;
        v11 = cell_8(v2, v5);
        float v12;
        v12 = dq_from_21(v0, v1, v3, v4, v8, v9, v10, v11);
        return put_9(v2, v5, v12);
    } else {
        return ;
    }
}
__device__ float dk_from_24(float * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7){
    while (1) {
        bool v8;
        v8 = v6 >= v2;
        if (v8){
            return v7;
        } else {
            unsigned int v9;
            v9 = v6 + 1u;
            unsigned int v10;
            v10 = v6 * v2;
            unsigned int v11;
            v11 = v10 + v4;
            float v12;
            v12 = cell_8(v0, v11);
            unsigned int v13;
            v13 = v6 * v3;
            unsigned int v14;
            v14 = v13 + v5;
            float v15;
            v15 = cell_8(v1, v14);
            float v16;
            v16 = v12 * v15;
            float v17;
            v17 = v7 + v16;
            {
                float * tmp65 = v0;
                float * tmp66 = v1;
                unsigned int tmp67 = v2;
                unsigned int tmp68 = v3;
                unsigned int tmp69 = v4;
                unsigned int tmp70 = v5;
                unsigned int tmp71 = v9;
                float tmp72 = v17;
                v0 = tmp65;
                v1 = tmp66;
                v2 = tmp67;
                v3 = tmp68;
                v4 = tmp69;
                v5 = tmp70;
                v6 = tmp71;
                v7 = tmp72;
            }
            continue;
        }
    }
}
__device__ float dv_from_25(float * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7){
    while (1) {
        bool v8;
        v8 = v6 >= v2;
        if (v8){
            return v7;
        } else {
            unsigned int v9;
            v9 = v6 + 1u;
            unsigned int v10;
            v10 = v6 * v2;
            unsigned int v11;
            v11 = v10 + v4;
            float v12;
            v12 = cell_8(v0, v11);
            unsigned int v13;
            v13 = v6 * v3;
            unsigned int v14;
            v14 = v13 + v5;
            float v15;
            v15 = cell_8(v1, v14);
            float v16;
            v16 = v12 * v15;
            float v17;
            v17 = v7 + v16;
            {
                float * tmp73 = v0;
                float * tmp74 = v1;
                unsigned int tmp75 = v2;
                unsigned int tmp76 = v3;
                unsigned int tmp77 = v4;
                unsigned int tmp78 = v5;
                unsigned int tmp79 = v9;
                float tmp80 = v17;
                v0 = tmp73;
                v1 = tmp74;
                v2 = tmp75;
                v3 = tmp76;
                v4 = tmp77;
                v5 = tmp78;
                v6 = tmp79;
                v7 = tmp80;
            }
            continue;
        }
    }
}
__device__ void kv_lane_23(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, unsigned int v6, unsigned int v7){
    unsigned int v8;
    v8 = threadIdx.x + blockIdx.x * blockDim.x;
    unsigned int v9;
    v9 = v6 * v7;
    bool v10;
    v10 = v8 < v9;
    if (v10){
        unsigned int v11;
        v11 = v8 / v7;
        unsigned int v12;
        v12 = v8 % v7;
        float v13;
        v13 = cell_8(v4, v8);
        float v14;
        v14 = dk_from_24(v0, v2, v6, v7, v11, v12, v11, v13);
        put_9(v4, v8, v14);
        float v15;
        v15 = cell_8(v5, v8);
        float v16;
        v16 = dv_from_25(v1, v3, v6, v7, v11, v12, v11, v15);
        return put_9(v5, v8, v16);
    } else {
        return ;
    }
}
extern "C" __global__ void cuda_device_entry0(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, unsigned int v7, unsigned int v8) {
    spiral_arena_enter();
    return row_lane_6(v0, v1, v2, v3, v4, v5, v6, v7, v8);
}
extern "C" __global__ void cuda_device_entry1(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, float * v7, unsigned int v8, unsigned int v9) {
    spiral_arena_enter();
    return dq_lane_20(v6, v1, v7, v8, v9);
}
extern "C" __global__ void cuda_device_entry2(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, float * v7, float * v8, unsigned int v9, unsigned int v10) {
    spiral_arena_enter();
    return kv_lane_23(v6, v4, v0, v3, v7, v8, v9, v10);
}
void put_4(float * v0, unsigned int v1, float v2){
    v0[v1] = v2;
    return ;
}
void fill_from_3(float * v0, unsigned int v1, unsigned int v2, unsigned int v3){
    while (1) {
        bool v4;
        v4 = v3 < v1;
        if (v4){
            unsigned int v5;
            v5 = v3 * 37u;
            unsigned int v6;
            v6 = v5 + v2;
            unsigned int v7;
            v7 = v6 % 23u;
            float v8;
            v8 = (float)v7;
            float v9;
            v9 = v8 / 7.0f;
            float v10;
            v10 = v9 - 1.5f;
            put_4(v0, v3, v10);
            unsigned int v11;
            v11 = v3 + 1u;
            {
                float * tmp0 = v0;
                unsigned int tmp1 = v1;
                unsigned int tmp2 = v2;
                unsigned int tmp3 = v11;
                v0 = tmp0;
                v1 = tmp1;
                v2 = tmp2;
                v3 = tmp3;
            }
            continue;
        } else {
            return ;
        }
    }
}
Tuple0 inputs_2(unsigned int v0, unsigned int v1){
    unsigned int v2;
    v2 = v0 * v1;
    float * v3 = nullptr;
    unsigned long long v4;
    v4 = (unsigned long long)v2;
    unsigned long long v5;
    v5 = v4 * 4ull;
    cudaError_t v6;
    v6 = cudaMallocManaged(&v3, v5);
    int v7;
    v7 = v6;
    bool v8;
    v8 = v7 != 0;
    if (v8){
        exit(3);
    } else {
    }
    float * v9 = nullptr;
    cudaError_t v10;
    v10 = cudaMallocManaged(&v9, v5);
    int v11;
    v11 = v10;
    bool v12;
    v12 = v11 != 0;
    if (v12){
        exit(3);
    } else {
    }
    float * v13 = nullptr;
    cudaError_t v14;
    v14 = cudaMallocManaged(&v13, v5);
    int v15;
    v15 = v14;
    bool v16;
    v16 = v15 != 0;
    if (v16){
        exit(3);
    } else {
    }
    float * v17 = nullptr;
    cudaError_t v18;
    v18 = cudaMallocManaged(&v17, v5);
    int v19;
    v19 = v18;
    bool v20;
    v20 = v19 != 0;
    if (v20){
        exit(3);
    } else {
    }
    unsigned int v21;
    v21 = 3u;
    unsigned int v22;
    v22 = 0u;
    fill_from_3(v3, v2, v21, v22);
    unsigned int v23;
    v23 = 5u;
    unsigned int v24;
    v24 = 0u;
    fill_from_3(v9, v2, v23, v24);
    unsigned int v25;
    v25 = 7u;
    unsigned int v26;
    v26 = 0u;
    fill_from_3(v13, v2, v25, v26);
    unsigned int v27;
    v27 = 11u;
    unsigned int v28;
    v28 = 0u;
    fill_from_3(v17, v2, v27, v28);
    unsigned int v29;
    v29 = v0 * v0;
    float * v30 = nullptr;
    unsigned long long v31;
    v31 = (unsigned long long)v29;
    unsigned long long v32;
    v32 = v31 * 4ull;
    cudaError_t v33;
    v33 = cudaMallocManaged(&v30, v32);
    int v34;
    v34 = v33;
    bool v35;
    v35 = v34 != 0;
    if (v35){
        exit(3);
    } else {
    }
    float * v36 = nullptr;
    cudaError_t v37;
    v37 = cudaMallocManaged(&v36, v32);
    int v38;
    v38 = v37;
    bool v39;
    v39 = v38 != 0;
    if (v39){
        exit(3);
    } else {
    }
    float * v40 = nullptr;
    cudaError_t v41;
    v41 = cudaMallocManaged(&v40, v32);
    int v42;
    v42 = v41;
    bool v43;
    v43 = v42 != 0;
    if (v43){
        exit(3);
    } else {
    }
    return Tuple0{v3, v9, v13, v17, v30, v36, v40};
}
void launch_rows_5(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, unsigned int v7, unsigned int v8){
    auto kernel = cuda_device_entry0;
    cudaLaunchConfig_t v9 = {0};
    v9.gridDim = (v7 + 63) / 64;
    v9.blockDim = 64;
    cudaError_t v10;
    v10 = cudaLaunchKernelEx(&v9, kernel, v0, v1, v2, v3, v4, v5, v6, v7, v8);
    if (v10) { printf("cuda_attn_grad launch %s", cudaGetErrorString(v10)); putchar(10); exit(7); };
    return ;
}
void launch_dq_19(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, float * v7, unsigned int v8, unsigned int v9){
    auto kernel = cuda_device_entry1;
    unsigned int v10;
    v10 = v8 * v9;
    cudaLaunchConfig_t v11 = {0};
    v11.gridDim = (v10 + 63) / 64;
    v11.blockDim = 64;
    cudaError_t v12;
    v12 = cudaLaunchKernelEx(&v11, kernel, v0, v1, v2, v3, v4, v5, v6, v7, v8, v9);
    if (v12) { printf("cuda_attn_grad launch %s", cudaGetErrorString(v12)); putchar(10); exit(7); };
    return ;
}
void launch_kv_22(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, float * v7, float * v8, unsigned int v9, unsigned int v10){
    auto kernel = cuda_device_entry2;
    unsigned int v11;
    v11 = v9 * v10;
    cudaLaunchConfig_t v12 = {0};
    v12.gridDim = (v11 + 63) / 64;
    v12.blockDim = 64;
    cudaError_t v13;
    v13 = cudaLaunchKernelEx(&v12, kernel, v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10);
    if (v13) { printf("cuda_attn_grad launch %s", cudaGetErrorString(v13)); putchar(10); exit(7); };
    return ;
}
void twin_26(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, unsigned int v7, unsigned int v8){
    float inv = 1.0f / sqrtf((float)v8 * 1.0f); float *p = (float *)malloc(sizeof(float) * v7); float *dp = (float *)malloc(sizeof(float) * v7); for (unsigned i = 0; i < v7; i++) { for (unsigned j = 0; j <= i; j++) { float acc = 0.0f; for (unsigned c = 0; c < v8; c++) acc = acc + v0[i * v8 + c] * v1[j * v8 + c]; p[j] = acc * inv; } float m = p[0]; for (unsigned j = 1; j <= i; j++) m = p[j] > m ? p[j] : m; float sum = 0.0f; for (unsigned j = 0; j <= i; j++) { float e = expf(p[j] - m); p[j] = e; sum = sum + e; } for (unsigned j = 0; j <= i; j++) p[j] = p[j] / sum; for (unsigned j = 0; j <= i; j++) { float acc = 0.0f; for (unsigned c = 0; c < v8; c++) acc = acc + v3[i * v8 + c] * v2[j * v8 + c]; dp[j] = acc; } float inner = 0.0f; for (unsigned j = 0; j <= i; j++) inner = inner + dp[j] * p[j]; for (unsigned j = 0; j <= i; j++) { float ds = p[j] * (dp[j] - inner) * inv; for (unsigned c = 0; c < v8; c++) v4[i * v8 + c] = v4[i * v8 + c] + ds * v1[j * v8 + c]; for (unsigned c = 0; c < v8; c++) v5[j * v8 + c] = v5[j * v8 + c] + ds * v0[i * v8 + c]; for (unsigned c = 0; c < v8; c++) v6[j * v8 + c] = v6[j * v8 + c] + p[j] * v3[i * v8 + c]; } } free(p); free(dp);
    return ;
}
float worst_from_27(float * v0, float * v1, unsigned int v2, unsigned int v3, float v4){
    while (1) {
        bool v5;
        v5 = v3 < v2;
        float v14;
        if (v5){
            float v6;
            v6 = v0[v3];
            float v7;
            v7 = v1[v3];
            float v8;
            v8 = v6 - v7;
            float v9;
            v9 = fabsf(v8);
            float v10;
            v10 = v1[v3];
            float v11;
            v11 = fabsf(v10);
            float v12;
            v12 = v11 + 1.0f;
            float v13;
            v13 = v9 / v12;
            v14 = v13;
        } else {
            v14 = 0.0f;
        }
        bool v15;
        v15 = v3 >= v2;
        if (v15){
            return v4;
        } else {
            unsigned int v16;
            v16 = v3 + 1u;
            bool v17;
            v17 = v14 > v4;
            float v18;
            if (v17){
                v18 = v14;
            } else {
                v18 = v4;
            }
            {
                float * tmp81 = v0;
                float * tmp82 = v1;
                unsigned int tmp83 = v2;
                unsigned int tmp84 = v16;
                float tmp85 = v18;
                v0 = tmp81;
                v1 = tmp82;
                v2 = tmp83;
                v3 = tmp84;
                v4 = tmp85;
            }
            continue;
        }
    }
}
float check_shape_1(unsigned int v0, unsigned int v1){
    float * v2; float * v3; float * v4; float * v5; float * v6; float * v7; float * v8;
    Tuple0 tmp4 = inputs_2(v0, v1);
    v2 = tmp4.v0; v3 = tmp4.v1; v4 = tmp4.v2; v5 = tmp4.v3; v6 = tmp4.v4; v7 = tmp4.v5; v8 = tmp4.v6;
    unsigned int v9;
    v9 = v0 * v1;
    float * v10 = nullptr;
    unsigned long long v11;
    v11 = (unsigned long long)v9;
    unsigned long long v12;
    v12 = v11 * 4ull;
    cudaError_t v13;
    v13 = cudaMallocManaged(&v10, v12);
    int v14;
    v14 = v13;
    bool v15;
    v15 = v14 != 0;
    if (v15){
        exit(3);
    } else {
    }
    float * v16 = nullptr;
    cudaError_t v17;
    v17 = cudaMallocManaged(&v16, v12);
    int v18;
    v18 = v17;
    bool v19;
    v19 = v18 != 0;
    if (v19){
        exit(3);
    } else {
    }
    float * v20 = nullptr;
    cudaError_t v21;
    v21 = cudaMallocManaged(&v20, v12);
    int v22;
    v22 = v21;
    bool v23;
    v23 = v22 != 0;
    if (v23){
        exit(3);
    } else {
    }
    float * v24 = nullptr;
    cudaError_t v25;
    v25 = cudaMallocManaged(&v24, v12);
    int v26;
    v26 = v25;
    bool v27;
    v27 = v26 != 0;
    if (v27){
        exit(3);
    } else {
    }
    float * v28 = nullptr;
    cudaError_t v29;
    v29 = cudaMallocManaged(&v28, v12);
    int v30;
    v30 = v29;
    bool v31;
    v31 = v30 != 0;
    if (v31){
        exit(3);
    } else {
    }
    float * v32 = nullptr;
    cudaError_t v33;
    v33 = cudaMallocManaged(&v32, v12);
    int v34;
    v34 = v33;
    bool v35;
    v35 = v34 != 0;
    if (v35){
        exit(3);
    } else {
    }
    launch_rows_5(v2, v3, v4, v5, v6, v7, v8, v0, v1);
    if (cudaDeviceSynchronize()) exit(8);
    launch_dq_19(v2, v3, v4, v5, v6, v7, v8, v10, v0, v1);
    launch_kv_22(v2, v3, v4, v5, v6, v7, v8, v16, v20, v0, v1);
    if (cudaDeviceSynchronize()) exit(8);
    twin_26(v2, v3, v4, v5, v24, v28, v32, v0, v1);
    unsigned int v36;
    v36 = 0u;
    float v37;
    v37 = 0.0f;
    float v38;
    v38 = worst_from_27(v10, v24, v9, v36, v37);
    unsigned int v39;
    v39 = 0u;
    float v40;
    v40 = 0.0f;
    float v41;
    v41 = worst_from_27(v16, v28, v9, v39, v40);
    unsigned int v42;
    v42 = 0u;
    float v43;
    v43 = 0.0f;
    float v44;
    v44 = worst_from_27(v20, v32, v9, v42, v43);
    printf("t %u d %u dq %.3e dk %.3e dv %.3e", v0, v1, (double)v38, (double)v41, (double)v44); putchar(10);
    float v45;
    v45 = fmaxf(v38, fmaxf(v41, v44));
    return v45;
}
void run_checks_0(){
    unsigned int v0;
    v0 = 1u;
    unsigned int v1;
    v1 = 48u;
    float v2;
    v2 = check_shape_1(v0, v1);
    unsigned int v3;
    v3 = 8u;
    unsigned int v4;
    v4 = 48u;
    float v5;
    v5 = check_shape_1(v3, v4);
    unsigned int v6;
    v6 = 64u;
    unsigned int v7;
    v7 = 32u;
    float v8;
    v8 = check_shape_1(v6, v7);
    unsigned int v9;
    v9 = 64u;
    unsigned int v10;
    v10 = 64u;
    float v11;
    v11 = check_shape_1(v9, v10);
    unsigned int v12;
    v12 = 256u;
    unsigned int v13;
    v13 = 48u;
    float v14;
    v14 = check_shape_1(v12, v13);
    unsigned int v15;
    v15 = 256u;
    unsigned int v16;
    v16 = 64u;
    float v17;
    v17 = check_shape_1(v15, v16);
    float v18;
    v18 = fmaxf(fmaxf(fmaxf(v2, v5), fmaxf(v8, v11)), fmaxf(v14, v17));
    printf("CUDA-ATTN-GRAD worst_rel %.3e %s", (double)v18, v18 <= 1e-5f ? "PASS" : "FAIL"); putchar(10);
    if (v18 > 1e-5f) exit(9);
    return ;
}
void cuda_host_entry0() {
    return run_checks_0();
}
