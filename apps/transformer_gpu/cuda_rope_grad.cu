#include "cuda_rope_grad.hpp"
__device__ void put_6(float * v0, unsigned int v1, float v2){
    v0[v1] = v2;
    return ;
}
__device__ float cell_7(float * v0, unsigned int v1){
    float v2;
    v2 = v0[v1];
    return v2;
}
__device__ void pair_lane_5(float * v0, unsigned int v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = threadIdx.x + blockIdx.x * blockDim.x;
    unsigned int v5;
    v5 = v1 / 2u;
    unsigned int v6;
    v6 = v3 * v5;
    bool v7;
    v7 = v4 < v6;
    if (v7){
        unsigned int v8;
        v8 = v4 / v5;
        unsigned int v9;
        v9 = v4 % v5;
        unsigned int v10;
        v10 = 2u * v9;
        unsigned int v11;
        v11 = v8 * v1;
        unsigned int v12;
        v12 = v11 + v10;
        float v13;
        v13 = -1.0f * ((float)v8 * (1.0f / powf(10000.0f, (float)(v10 % v2) / (float)v2)));
        float v14;
        v14 = cosf(v13);
        float v15;
        v15 = sinf(v13);
        float v16;
        v16 = cell_7(v0, v12);
        unsigned int v17;
        v17 = v12 + 1u;
        float v18;
        v18 = cell_7(v0, v17);
        float v19;
        v19 = v16 * v14;
        float v20;
        v20 = v18 * v15;
        float v21;
        v21 = v19 - v20;
        put_6(v0, v12, v21);
        float v22;
        v22 = v16 * v15;
        float v23;
        v23 = v18 * v14;
        float v24;
        v24 = v22 + v23;
        return put_6(v0, v17, v24);
    } else {
        return ;
    }
}
extern "C" __global__ void cuda_device_entry0(float * v0, unsigned int v1, unsigned int v2, unsigned int v3) {
    spiral_arena_enter();
    return pair_lane_5(v0, v1, v2, v3);
}
void put_3(float * v0, unsigned int v1, float v2){
    v0[v1] = v2;
    return ;
}
void fill_from_2(float * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4){
    while (1) {
        bool v5;
        v5 = v4 < v2;
        if (v5){
            unsigned int v6;
            v6 = v4 * 37u;
            unsigned int v7;
            v7 = v6 + v3;
            unsigned int v8;
            v8 = v7 % 23u;
            float v9;
            v9 = (float)v8;
            float v10;
            v10 = v9 / 7.0f;
            float v11;
            v11 = v10 - 1.5f;
            put_3(v0, v4, v11);
            put_3(v1, v4, v11);
            unsigned int v12;
            v12 = v4 + 1u;
            {
                float * tmp0 = v0;
                float * tmp1 = v1;
                unsigned int tmp2 = v2;
                unsigned int tmp3 = v3;
                unsigned int tmp4 = v12;
                v0 = tmp0;
                v1 = tmp1;
                v2 = tmp2;
                v3 = tmp3;
                v4 = tmp4;
            }
            continue;
        } else {
            return ;
        }
    }
}
void launch_pairs_4(float * v0, unsigned int v1, unsigned int v2, unsigned int v3){
    auto kernel = cuda_device_entry0;
    unsigned int v4;
    v4 = v1 / 2u;
    unsigned int v5;
    v5 = v3 * v4;
    cudaLaunchConfig_t v6 = {0};
    v6.gridDim = (v5 + 63) / 64;
    v6.blockDim = 64;
    cudaError_t v7;
    v7 = cudaLaunchKernelEx(&v6, kernel, v0, v1, v2, v3);
    if (v7) { printf("cuda_rope_grad launch %s", cudaGetErrorString(v7)); putchar(10); exit(7); };
    return ;
}
void twin_8(float * v0, unsigned int v1, unsigned int v2, unsigned int v3){
    for (unsigned t = 0; t < v3; t++) for (unsigned i = 0; i + 1 < v1; i += 2) { float a = -1.0f * ((float)t * (1.0f / powf(10000.0f, (float)(i % v2) / (float)v2))); float c = cosf(a), s = sinf(a); float x0 = v0[t * v1 + i], x1 = v0[t * v1 + i + 1]; v0[t * v1 + i] = x0 * c - x1 * s; v0[t * v1 + i + 1] = x0 * s + x1 * c; };
    return ;
}
float worst_from_9(float * v0, float * v1, unsigned int v2, unsigned int v3, float v4){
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
                float * tmp5 = v0;
                float * tmp6 = v1;
                unsigned int tmp7 = v2;
                unsigned int tmp8 = v16;
                float tmp9 = v18;
                v0 = tmp5;
                v1 = tmp6;
                v2 = tmp7;
                v3 = tmp8;
                v4 = tmp9;
            }
            continue;
        }
    }
}
float check_shape_1(unsigned int v0, unsigned int v1, unsigned int v2){
    unsigned int v3;
    v3 = v0 * v1;
    float * v4 = nullptr;
    unsigned long long v5;
    v5 = (unsigned long long)v3;
    unsigned long long v6;
    v6 = v5 * 4ull;
    cudaError_t v7;
    v7 = cudaMallocManaged(&v4, v6);
    int v8;
    v8 = v7;
    bool v9;
    v9 = v8 != 0;
    if (v9){
        exit(3);
    } else {
    }
    float * v10 = nullptr;
    cudaError_t v11;
    v11 = cudaMallocManaged(&v10, v6);
    int v12;
    v12 = v11;
    bool v13;
    v13 = v12 != 0;
    if (v13){
        exit(3);
    } else {
    }
    unsigned int v14;
    v14 = 11u;
    unsigned int v15;
    v15 = 0u;
    fill_from_2(v4, v10, v3, v14, v15);
    launch_pairs_4(v4, v1, v2, v0);
    if (cudaDeviceSynchronize()) exit(8);
    twin_8(v10, v1, v2, v0);
    unsigned int v16;
    v16 = 0u;
    float v17;
    v17 = 0.0f;
    float v18;
    v18 = worst_from_9(v4, v10, v3, v16, v17);
    printf("rows %u width %u hs %u worst_rel %.3e", v0, v1, v2, (double)v18); putchar(10);
    return v18;
}
void run_checks_0(){
    unsigned int v0;
    v0 = 1u;
    unsigned int v1;
    v1 = 288u;
    unsigned int v2;
    v2 = 48u;
    float v3;
    v3 = check_shape_1(v0, v1, v2);
    unsigned int v4;
    v4 = 16u;
    unsigned int v5;
    v5 = 288u;
    unsigned int v6;
    v6 = 48u;
    float v7;
    v7 = check_shape_1(v4, v5, v6);
    unsigned int v8;
    v8 = 256u;
    unsigned int v9;
    v9 = 288u;
    unsigned int v10;
    v10 = 48u;
    float v11;
    v11 = check_shape_1(v8, v9, v10);
    unsigned int v12;
    v12 = 64u;
    unsigned int v13;
    v13 = 768u;
    unsigned int v14;
    v14 = 64u;
    float v15;
    v15 = check_shape_1(v12, v13, v14);
    unsigned int v16;
    v16 = 32u;
    unsigned int v17;
    v17 = 2048u;
    unsigned int v18;
    v18 = 128u;
    float v19;
    v19 = check_shape_1(v16, v17, v18);
    unsigned int v20;
    v20 = 256u;
    unsigned int v21;
    v21 = 64u;
    unsigned int v22;
    v22 = 8u;
    float v23;
    v23 = check_shape_1(v20, v21, v22);
    float v24;
    v24 = fmaxf(fmaxf(fmaxf(v3, v7), fmaxf(v11, v15)), fmaxf(v19, v23));
    printf("CUDA-ROPE-GRAD worst_rel %.3e %s", (double)v24, v24 <= 1e-5f ? "PASS" : "FAIL"); putchar(10);
    if (v24 > 1e-5f) exit(9);
    return ;
}
void cuda_host_entry0() {
    return run_checks_0();
}
