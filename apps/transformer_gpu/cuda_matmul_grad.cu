#include "cuda_matmul_grad.hpp"
__device__ void put_6(float * v0, unsigned int v1, float v2){
    v0[v1] = v2;
    return ;
}
__device__ float cell_7(float * v0, unsigned int v1){
    float v2;
    v2 = v0[v1];
    return v2;
}
__device__ float column_from_8(float * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        bool v7;
        v7 = v5 >= v3;
        if (v7){
            return v6;
        } else {
            unsigned int v8;
            v8 = v5 + 1u;
            float v9;
            v9 = cell_7(v1, v5);
            unsigned int v10;
            v10 = v5 * v2;
            unsigned int v11;
            v11 = v10 + v4;
            float v12;
            v12 = cell_7(v0, v11);
            float v13;
            v13 = v9 * v12;
            float v14;
            v14 = v6 + v13;
            {
                float * tmp4 = v0;
                float * tmp5 = v1;
                unsigned int tmp6 = v2;
                unsigned int tmp7 = v3;
                unsigned int tmp8 = v4;
                unsigned int tmp9 = v8;
                float tmp10 = v14;
                v0 = tmp4;
                v1 = tmp5;
                v2 = tmp6;
                v3 = tmp7;
                v4 = tmp8;
                v5 = tmp9;
                v6 = tmp10;
            }
            continue;
        }
    }
}
__device__ void dx_lane_5(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = threadIdx.x + blockIdx.x * blockDim.x;
    bool v6;
    v6 = v5 < v3;
    if (v6){
        unsigned int v7;
        v7 = 0u;
        float v8;
        v8 = cell_7(v2, v5);
        float v9;
        v9 = column_from_8(v0, v1, v3, v4, v5, v7, v8);
        return put_6(v2, v5, v9);
    } else {
        return ;
    }
}
__device__ void dw_lane_10(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4){
    unsigned int v5;
    v5 = threadIdx.x + blockIdx.x * blockDim.x;
    unsigned int v6;
    v6 = v3 * v4;
    bool v7;
    v7 = v5 < v6;
    if (v7){
        float v8;
        v8 = cell_7(v2, v5);
        unsigned int v9;
        v9 = v5 / v3;
        float v10;
        v10 = cell_7(v1, v9);
        unsigned int v11;
        v11 = v5 % v3;
        float v12;
        v12 = cell_7(v0, v11);
        float v13;
        v13 = v10 * v12;
        float v14;
        v14 = v8 + v13;
        return put_6(v2, v5, v14);
    } else {
        return ;
    }
}
extern "C" __global__ void cuda_device_entry0(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4) {
    spiral_arena_enter();
    return dx_lane_5(v0, v1, v2, v3, v4);
}
extern "C" __global__ void cuda_device_entry1(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4) {
    spiral_arena_enter();
    return dw_lane_10(v0, v1, v2, v3, v4);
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
void launch_dx_4(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4){
    auto kernel = cuda_device_entry0;
    cudaLaunchConfig_t v5 = {0};
    v5.gridDim = (v3 + 63) / 64;
    v5.blockDim = 64;
    cudaError_t v6;
    v6 = cudaLaunchKernelEx(&v5, kernel, v0, v1, v2, v3, v4);
    if (v6) { printf("cuda_matmul_grad launch %s", cudaGetErrorString(v6)); putchar(10); exit(7); };
    return ;
}
void launch_dw_9(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4){
    auto kernel = cuda_device_entry1;
    unsigned int v5;
    v5 = v3 * v4;
    cudaLaunchConfig_t v6 = {0};
    v6.gridDim = (v5 + 63) / 64;
    v6.blockDim = 64;
    cudaError_t v7;
    v7 = cudaLaunchKernelEx(&v6, kernel, v0, v1, v2, v3, v4);
    if (v7) { printf("cuda_matmul_grad launch %s", cudaGetErrorString(v7)); putchar(10); exit(7); };
    return ;
}
void twin_rows_11(float * v0, float * v1, float * v2, float * v3, float * v4, unsigned int v5, unsigned int v6, unsigned int v7){
    while (1) {
        bool v8;
        v8 = v7 < v6;
        if (v8){
            for (unsigned j = 0; j < v5; j++) { v3[j] += v2[v7] * v0[v7 * v5 + j]; v4[v7 * v5 + j] += v2[v7] * v1[j]; };
            unsigned int v9;
            v9 = v7 + 1u;
            {
                float * tmp11 = v0;
                float * tmp12 = v1;
                float * tmp13 = v2;
                float * tmp14 = v3;
                float * tmp15 = v4;
                unsigned int tmp16 = v5;
                unsigned int tmp17 = v6;
                unsigned int tmp18 = v9;
                v0 = tmp11;
                v1 = tmp12;
                v2 = tmp13;
                v3 = tmp14;
                v4 = tmp15;
                v5 = tmp16;
                v6 = tmp17;
                v7 = tmp18;
            }
            continue;
        } else {
            return ;
        }
    }
}
float worst_from_12(float * v0, float * v1, unsigned int v2, unsigned int v3, float v4){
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
                float * tmp19 = v0;
                float * tmp20 = v1;
                unsigned int tmp21 = v2;
                unsigned int tmp22 = v16;
                float tmp23 = v18;
                v0 = tmp19;
                v1 = tmp20;
                v2 = tmp21;
                v3 = tmp22;
                v4 = tmp23;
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
    v10 = (unsigned long long)v0;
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
    unsigned long long v16;
    v16 = (unsigned long long)v1;
    unsigned long long v17;
    v17 = v16 * 4ull;
    cudaError_t v18;
    v18 = cudaMallocManaged(&v15, v17);
    int v19;
    v19 = v18;
    bool v20;
    v20 = v19 != 0;
    if (v20){
        exit(3);
    } else {
    }
    float * v21 = nullptr;
    cudaError_t v22;
    v22 = cudaMallocManaged(&v21, v11);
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
    unsigned int v37;
    v37 = 3u;
    unsigned int v38;
    v38 = 0u;
    fill_from_2(v3, v2, v37, v38);
    unsigned int v39;
    v39 = 5u;
    unsigned int v40;
    v40 = 0u;
    fill_from_2(v9, v0, v39, v40);
    unsigned int v41;
    v41 = 7u;
    unsigned int v42;
    v42 = 0u;
    fill_from_2(v15, v1, v41, v42);
    launch_dx_4(v3, v15, v21, v0, v1);
    launch_dw_9(v9, v15, v25, v0, v1);
    if (cudaDeviceSynchronize()) exit(8);
    unsigned int v43;
    v43 = 0u;
    twin_rows_11(v3, v9, v15, v29, v33, v0, v1, v43);
    unsigned int v44;
    v44 = 0u;
    float v45;
    v45 = 0.0f;
    float v46;
    v46 = worst_from_12(v21, v29, v0, v44, v45);
    unsigned int v47;
    v47 = 0u;
    float v48;
    v48 = 0.0f;
    float v49;
    v49 = worst_from_12(v25, v33, v2, v47, v48);
    printf("shape n %u d %u worst_rel_dx %.3e worst_rel_dw %.3e", v0, v1, (double)v46, (double)v49); putchar(10);
    bool v50;
    v50 = v46 > v49;
    if (v50){
        return v46;
    } else {
        return v49;
    }
}
void run_checks_0(){
    unsigned int v0;
    v0 = 288u;
    unsigned int v1;
    v1 = 288u;
    float v2;
    v2 = check_shape_1(v0, v1);
    unsigned int v3;
    v3 = 288u;
    unsigned int v4;
    v4 = 768u;
    float v5;
    v5 = check_shape_1(v3, v4);
    unsigned int v6;
    v6 = 768u;
    unsigned int v7;
    v7 = 288u;
    float v8;
    v8 = check_shape_1(v6, v7);
    unsigned int v9;
    v9 = 768u;
    unsigned int v10;
    v10 = 2048u;
    float v11;
    v11 = check_shape_1(v9, v10);
    unsigned int v12;
    v12 = 2048u;
    unsigned int v13;
    v13 = 768u;
    float v14;
    v14 = check_shape_1(v12, v13);
    unsigned int v15;
    v15 = 288u;
    unsigned int v16;
    v16 = 32000u;
    float v17;
    v17 = check_shape_1(v15, v16);
    float v18;
    v18 = fmaxf(fmaxf(fmaxf(v2, v5), fmaxf(v8, v11)), fmaxf(v14, v17));
    printf("CUDA-MATMUL-GRAD worst_rel %.3e %s", (double)v18, v18 <= 1e-5f ? "PASS" : "FAIL"); putchar(10);
    if (v18 > 1e-5f) exit(9);
    return ;
}
void cuda_host_entry0() {
    return run_checks_0();
}
