#include "cuda_rmsnorm_grad.hpp"
__device__ float cell_7(float * v0, unsigned int v1){
    float v2;
    v2 = v0[v1];
    return v2;
}
__device__ void put_8(float * v0, unsigned int v1, float v2){
    v0[v1] = v2;
    return ;
}
__device__ void dx_from_6(float * v0, float * v1, float * v2, float * v3, unsigned int v4, unsigned int v5, float v6, float v7, unsigned int v8){
    while (1) {
        bool v9;
        v9 = v8 < v5;
        if (v9){
            unsigned int v10;
            v10 = v4 + v8;
            float v11;
            v11 = cell_7(v0, v10);
            float v12;
            v12 = cell_7(v3, v8);
            float v13;
            v13 = v6 * v12;
            float v14;
            v14 = cell_7(v1, v10);
            float v15;
            v15 = v13 * v14;
            float v16;
            v16 = v11 + v15;
            float v17;
            v17 = cell_7(v2, v10);
            float v18;
            v18 = v7 * v17;
            float v19;
            v19 = v16 - v18;
            put_8(v0, v10, v19);
            unsigned int v20;
            v20 = v8 + 1u;
            {
                float * tmp4 = v0;
                float * tmp5 = v1;
                float * tmp6 = v2;
                float * tmp7 = v3;
                unsigned int tmp8 = v4;
                unsigned int tmp9 = v5;
                float tmp10 = v6;
                float tmp11 = v7;
                unsigned int tmp12 = v20;
                v0 = tmp4;
                v1 = tmp5;
                v2 = tmp6;
                v3 = tmp7;
                v4 = tmp8;
                v5 = tmp9;
                v6 = tmp10;
                v7 = tmp11;
                v8 = tmp12;
            }
            continue;
        } else {
            return ;
        }
    }
}
__device__ float squares_from_9(float * v0, unsigned int v1, unsigned int v2, unsigned int v3, float v4){
    while (1) {
        bool v5;
        v5 = v3 >= v2;
        if (v5){
            return v4;
        } else {
            unsigned int v6;
            v6 = v3 + 1u;
            unsigned int v7;
            v7 = v1 + v3;
            float v8;
            v8 = cell_7(v0, v7);
            float v9;
            v9 = cell_7(v0, v7);
            float v10;
            v10 = v8 * v9;
            float v11;
            v11 = v4 + v10;
            {
                float * tmp13 = v0;
                unsigned int tmp14 = v1;
                unsigned int tmp15 = v2;
                unsigned int tmp16 = v6;
                float tmp17 = v11;
                v0 = tmp13;
                v1 = tmp14;
                v2 = tmp15;
                v3 = tmp16;
                v4 = tmp17;
            }
            continue;
        }
    }
}
__device__ float weighted_from_10(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        bool v7;
        v7 = v5 >= v4;
        if (v7){
            return v6;
        } else {
            unsigned int v8;
            v8 = v5 + 1u;
            unsigned int v9;
            v9 = v3 + v5;
            float v10;
            v10 = cell_7(v0, v9);
            float v11;
            v11 = cell_7(v1, v5);
            float v12;
            v12 = v10 * v11;
            float v13;
            v13 = cell_7(v2, v9);
            float v14;
            v14 = v12 * v13;
            float v15;
            v15 = v6 + v14;
            {
                float * tmp18 = v0;
                float * tmp19 = v1;
                float * tmp20 = v2;
                unsigned int tmp21 = v3;
                unsigned int tmp22 = v4;
                unsigned int tmp23 = v8;
                float tmp24 = v15;
                v0 = tmp18;
                v1 = tmp19;
                v2 = tmp20;
                v3 = tmp21;
                v4 = tmp22;
                v5 = tmp23;
                v6 = tmp24;
            }
            continue;
        }
    }
}
__device__ void row_lane_5(float * v0, float * v1, float * v2, float * v3, float * v4, unsigned int v5, unsigned int v6){
    unsigned int v7;
    v7 = threadIdx.x + blockIdx.x * blockDim.x;
    bool v8;
    v8 = v7 < v6;
    if (v8){
        unsigned int v9;
        v9 = v7 * v5;
        unsigned int v10;
        v10 = 0u;
        float v11;
        v11 = 0.0f;
        float v12;
        v12 = squares_from_9(v0, v9, v5, v10, v11);
        unsigned int v13;
        v13 = 0u;
        float v14;
        v14 = 0.0f;
        float v15;
        v15 = weighted_from_10(v2, v1, v0, v9, v5, v13, v14);
        float v16;
        v16 = 1.0f / sqrtf(v12 / (float)v5 + 0.00001f);
        float v17;
        v17 = v16 * v16 * v16 / (float)v5 * v15;
        put_8(v4, v7, v16);
        unsigned int v18;
        v18 = 0u;
        return dx_from_6(v3, v2, v0, v1, v9, v5, v16, v17, v18);
    } else {
        return ;
    }
}
__device__ float dw_from_13(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7){
    while (1) {
        bool v8;
        v8 = v6 >= v4;
        if (v8){
            return v7;
        } else {
            unsigned int v9;
            v9 = v6 + 1u;
            unsigned int v10;
            v10 = v6 * v3;
            unsigned int v11;
            v11 = v10 + v5;
            float v12;
            v12 = cell_7(v0, v11);
            float v13;
            v13 = cell_7(v2, v6);
            float v14;
            v14 = v12 * v13;
            float v15;
            v15 = cell_7(v1, v11);
            float v16;
            v16 = v14 * v15;
            float v17;
            v17 = v7 + v16;
            {
                float * tmp25 = v0;
                float * tmp26 = v1;
                float * tmp27 = v2;
                unsigned int tmp28 = v3;
                unsigned int tmp29 = v4;
                unsigned int tmp30 = v5;
                unsigned int tmp31 = v9;
                float tmp32 = v17;
                v0 = tmp25;
                v1 = tmp26;
                v2 = tmp27;
                v3 = tmp28;
                v4 = tmp29;
                v5 = tmp30;
                v6 = tmp31;
                v7 = tmp32;
            }
            continue;
        }
    }
}
__device__ void dw_lane_12(float * v0, float * v1, float * v2, float * v3, unsigned int v4, unsigned int v5){
    unsigned int v6;
    v6 = threadIdx.x + blockIdx.x * blockDim.x;
    bool v7;
    v7 = v6 < v4;
    if (v7){
        unsigned int v8;
        v8 = 0u;
        float v9;
        v9 = cell_7(v3, v6);
        float v10;
        v10 = dw_from_13(v1, v0, v2, v4, v5, v6, v8, v9);
        return put_8(v3, v6, v10);
    } else {
        return ;
    }
}
extern "C" __global__ void cuda_device_entry0(float * v0, float * v1, float * v2, float * v3, float * v4, unsigned int v5, unsigned int v6) {
    spiral_arena_enter();
    return row_lane_5(v0, v1, v2, v3, v4, v5, v6);
}
extern "C" __global__ void cuda_device_entry1(float * v0, float * v1, float * v2, float * v3, unsigned int v4, unsigned int v5) {
    spiral_arena_enter();
    return dw_lane_12(v0, v1, v2, v3, v4, v5);
}
void put_3(float * v0, unsigned int v1, float v2){
    v0[v1] = v2;
    return ;
}
void fill_from_2(float * v0, unsigned int v1, unsigned int v2, unsigned int v3){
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
            put_3(v0, v3, v10);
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
void launch_rows_4(float * v0, float * v1, float * v2, float * v3, float * v4, unsigned int v5, unsigned int v6){
    auto kernel = cuda_device_entry0;
    cudaLaunchConfig_t v7 = {0};
    v7.gridDim = (v6 + 63) / 64;
    v7.blockDim = 64;
    cudaError_t v8;
    v8 = cudaLaunchKernelEx(&v7, kernel, v0, v1, v2, v3, v4, v5, v6);
    if (v8) { printf("cuda_rmsnorm_grad launch %s", cudaGetErrorString(v8)); putchar(10); exit(7); };
    return ;
}
void launch_dw_11(float * v0, float * v1, float * v2, float * v3, unsigned int v4, unsigned int v5){
    auto kernel = cuda_device_entry1;
    cudaLaunchConfig_t v6 = {0};
    v6.gridDim = (v4 + 63) / 64;
    v6.blockDim = 64;
    cudaError_t v7;
    v7 = cudaLaunchKernelEx(&v6, kernel, v0, v1, v2, v3, v4, v5);
    if (v7) { printf("cuda_rmsnorm_grad launch %s", cudaGetErrorString(v7)); putchar(10); exit(7); };
    return ;
}
void twin_14(float * v0, float * v1, float * v2, float * v3, float * v4, unsigned int v5, unsigned int v6){
    for (unsigned r = 0; r < v6; r++) { unsigned b = r * v5; float sq = 0.0f; for (unsigned i = 0; i < v5; i++) sq = sq + v0[b + i] * v0[b + i]; float s = 1.0f / sqrtf(sq / (float)v5 + 0.00001f); float ws = 0.0f; for (unsigned i = 0; i < v5; i++) ws = ws + v2[b + i] * v1[i] * v0[b + i]; float c = s * s * s / (float)v5 * ws; for (unsigned i = 0; i < v5; i++) { v4[i] = v4[i] + v2[b + i] * s * v0[b + i]; v3[b + i] = v3[b + i] + s * v1[i] * v2[b + i] - c * v0[b + i]; } };
    return ;
}
float worst_from_15(float * v0, float * v1, unsigned int v2, unsigned int v3, float v4){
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
                float * tmp33 = v0;
                float * tmp34 = v1;
                unsigned int tmp35 = v2;
                unsigned int tmp36 = v16;
                float tmp37 = v18;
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
float check_shape_1(unsigned int v0, unsigned int v1){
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
    unsigned long long v10;
    v10 = (unsigned long long)v1;
    unsigned long long v11;
    v11 = v10 * 4ull;
    cudaError_t v12;
    v12 = cudaMallocManaged(&v9, v11);
    int v13;
    v13 = v12;
    bool v14;
    v14 = v13 != 0;
    if (v14){
        exit(3);
    } else {
    }
    float * v15 = nullptr;
    cudaError_t v16;
    v16 = cudaMallocManaged(&v15, v5);
    int v17;
    v17 = v16;
    bool v18;
    v18 = v17 != 0;
    if (v18){
        exit(3);
    } else {
    }
    float * v19 = nullptr;
    unsigned long long v20;
    v20 = (unsigned long long)v0;
    unsigned long long v21;
    v21 = v20 * 4ull;
    cudaError_t v22;
    v22 = cudaMallocManaged(&v19, v21);
    int v23;
    v23 = v22;
    bool v24;
    v24 = v23 != 0;
    if (v24){
        exit(3);
    } else {
    }
    float * v25 = nullptr;
    cudaError_t v26;
    v26 = cudaMallocManaged(&v25, v5);
    int v27;
    v27 = v26;
    bool v28;
    v28 = v27 != 0;
    if (v28){
        exit(3);
    } else {
    }
    float * v29 = nullptr;
    cudaError_t v30;
    v30 = cudaMallocManaged(&v29, v11);
    int v31;
    v31 = v30;
    bool v32;
    v32 = v31 != 0;
    if (v32){
        exit(3);
    } else {
    }
    float * v33 = nullptr;
    cudaError_t v34;
    v34 = cudaMallocManaged(&v33, v5);
    int v35;
    v35 = v34;
    bool v36;
    v36 = v35 != 0;
    if (v36){
        exit(3);
    } else {
    }
    float * v37 = nullptr;
    cudaError_t v38;
    v38 = cudaMallocManaged(&v37, v11);
    int v39;
    v39 = v38;
    bool v40;
    v40 = v39 != 0;
    if (v40){
        exit(3);
    } else {
    }
    unsigned int v41;
    v41 = 5u;
    unsigned int v42;
    v42 = 0u;
    fill_from_2(v3, v2, v41, v42);
    unsigned int v43;
    v43 = 3u;
    unsigned int v44;
    v44 = 0u;
    fill_from_2(v9, v1, v43, v44);
    unsigned int v45;
    v45 = 7u;
    unsigned int v46;
    v46 = 0u;
    fill_from_2(v15, v2, v45, v46);
    launch_rows_4(v3, v9, v15, v25, v19, v1, v0);
    if (cudaDeviceSynchronize()) exit(8);
    launch_dw_11(v3, v15, v19, v29, v1, v0);
    if (cudaDeviceSynchronize()) exit(8);
    twin_14(v3, v9, v15, v33, v37, v1, v0);
    unsigned int v47;
    v47 = 0u;
    float v48;
    v48 = 0.0f;
    float v49;
    v49 = worst_from_15(v25, v33, v2, v47, v48);
    unsigned int v50;
    v50 = 0u;
    float v51;
    v51 = 0.0f;
    float v52;
    v52 = worst_from_15(v29, v37, v1, v50, v51);
    printf("rows %u n %u worst_rel_dx %.3e dw %.3e", v0, v1, (double)v49, (double)v52); putchar(10);
    bool v53;
    v53 = v49 > v52;
    if (v53){
        return v49;
    } else {
        return v52;
    }
}
void run_checks_0(){
    unsigned int v0;
    v0 = 1u;
    unsigned int v1;
    v1 = 288u;
    float v2;
    v2 = check_shape_1(v0, v1);
    unsigned int v3;
    v3 = 8u;
    unsigned int v4;
    v4 = 288u;
    float v5;
    v5 = check_shape_1(v3, v4);
    unsigned int v6;
    v6 = 256u;
    unsigned int v7;
    v7 = 288u;
    float v8;
    v8 = check_shape_1(v6, v7);
    unsigned int v9;
    v9 = 64u;
    unsigned int v10;
    v10 = 768u;
    float v11;
    v11 = check_shape_1(v9, v10);
    unsigned int v12;
    v12 = 16u;
    unsigned int v13;
    v13 = 2048u;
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
    printf("CUDA-RMSNORM-GRAD worst_rel %.3e %s", (double)v18, v18 <= 1e-5f ? "PASS" : "FAIL"); putchar(10);
    if (v18 > 1e-5f) exit(9);
    return ;
}
void cuda_host_entry0() {
    return run_checks_0();
}
