#include "cuda_attn.hpp"
__device__ unsigned int word_8(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = v0[v1];
    return v2;
}
__device__ unsigned int dim_of_9(unsigned int * v0){
    unsigned int v1;
    v1 = 0u;
    return word_8(v0, v1);
}
__device__ unsigned int rms_base_7(unsigned int * v0){
    unsigned int v1;
    v1 = 5u;
    unsigned int v2;
    v2 = word_8(v0, v1);
    unsigned int v3;
    v3 = dim_of_9(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = 7u + v4;
    return v5;
}
__device__ unsigned int wq_base_6(unsigned int * v0){
    unsigned int v1;
    v1 = rms_base_7(v0);
    unsigned int v2;
    v2 = 2u;
    unsigned int v3;
    v3 = word_8(v0, v2);
    unsigned int v4;
    v4 = dim_of_9(v0);
    unsigned int v5;
    v5 = v3 * v4;
    unsigned int v6;
    v6 = v1 + v5;
    return v6;
}
__device__ unsigned int kv_dim_of_10(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_9(v0);
    unsigned int v2;
    v2 = 4u;
    unsigned int v3;
    v3 = word_8(v0, v2);
    unsigned int v4;
    v4 = v1 * v3;
    unsigned int v5;
    v5 = 3u;
    unsigned int v6;
    v6 = word_8(v0, v5);
    unsigned int v7;
    v7 = v4 / v6;
    return v7;
}
__device__ unsigned int hs_of_11(unsigned int * v0){
    unsigned int v1;
    v1 = dim_of_9(v0);
    unsigned int v2;
    v2 = 3u;
    unsigned int v3;
    v3 = word_8(v0, v2);
    unsigned int v4;
    v4 = v1 / v3;
    return v4;
}
__device__ unsigned int rope_base_5(unsigned int * v0){
    unsigned int v1;
    v1 = wq_base_6(v0);
    unsigned int v2;
    v2 = 2u;
    unsigned int v3;
    v3 = word_8(v0, v2);
    unsigned int v4;
    v4 = dim_of_9(v0);
    unsigned int v5;
    v5 = v3 * v4;
    unsigned int v6;
    v6 = dim_of_9(v0);
    unsigned int v7;
    v7 = 2u * v6;
    unsigned int v8;
    v8 = kv_dim_of_10(v0);
    unsigned int v9;
    v9 = 2u * v8;
    unsigned int v10;
    v10 = v7 + v9;
    unsigned int v11;
    v11 = 1u;
    unsigned int v12;
    v12 = word_8(v0, v11);
    unsigned int v13;
    v13 = 3u * v12;
    unsigned int v14;
    v14 = v10 + v13;
    unsigned int v15;
    v15 = v14 + 1u;
    unsigned int v16;
    v16 = v5 * v15;
    unsigned int v17;
    v17 = v1 + v16;
    unsigned int v18;
    v18 = dim_of_9(v0);
    unsigned int v19;
    v19 = v17 + v18;
    unsigned int v20;
    v20 = 6u;
    unsigned int v21;
    v21 = word_8(v0, v20);
    unsigned int v22;
    v22 = hs_of_11(v0);
    unsigned int v23;
    v23 = v21 * v22;
    unsigned int v24;
    v24 = v19 + v23;
    return v24;
}
__device__ float weight_12(unsigned int * v0, unsigned int v1){
    float v2;
    v2 = __uint_as_float(v0[v1]);
    return v2;
}
__device__ float row_dot_14(unsigned int * v0, unsigned int v1, unsigned int v2, float v3, unsigned int v4, unsigned int v5, float v6){
    while (1) {
        unsigned int v7;
        v7 = dim_of_9(v0);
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
            v12 = weight_12(v0, v11);
            unsigned int v13;
            v13 = rms_base_7(v0);
            unsigned int v14;
            v14 = v13 + v5;
            float v15;
            v15 = weight_12(v0, v14);
            unsigned int v16;
            v16 = v2 + v5;
            float v17;
            v17 = weight_12(v0, v16);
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
__device__ unsigned int emb_of_pos_15(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = v1 + 1u;
    unsigned int v3;
    v3 = dim_of_9(v0);
    unsigned int v4;
    v4 = v2 * v3;
    unsigned int v5;
    v5 = 7u + v4;
    return v5;
}
__device__ float sum_squares_17(unsigned int * v0, unsigned int v1, unsigned int v2, unsigned int v3, float v4){
    while (1) {
        bool v5;
        v5 = v3 == v2;
        if (v5){
            return v4;
        } else {
            unsigned int v6;
            v6 = v1 + v3;
            float v7;
            v7 = weight_12(v0, v6);
            unsigned int v8;
            v8 = v3 + 1u;
            float v9;
            v9 = fmaf(v7, v7, v4);
            {
                unsigned int * tmp7 = v0;
                unsigned int tmp8 = v1;
                unsigned int tmp9 = v2;
                unsigned int tmp10 = v8;
                float tmp11 = v9;
                v0 = tmp7;
                v1 = tmp8;
                v2 = tmp9;
                v3 = tmp10;
                v4 = tmp11;
            }
            continue;
        }
    }
}
__device__ float inv_rms_16(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = dim_of_9(v0);
    unsigned int v3;
    v3 = 0u;
    float v4;
    v4 = 0.0f;
    float v5;
    v5 = sum_squares_17(v0, v1, v2, v3, v4);
    float v6;
    v6 = v5 / (float)v2;
    float v7;
    v7 = v6 + 1E-05f;
    float v8;
    v8 = 1.0f / sqrtf(v7);
    return v8;
}
__device__ float proj_13(unsigned int * v0, unsigned int v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = emb_of_pos_15(v0, v2);
    float v5;
    v5 = inv_rms_16(v0, v4);
    unsigned int v6;
    v6 = 0u;
    float v7;
    v7 = 0.0f;
    return row_dot_14(v0, v1, v4, v5, v3, v6, v7);
}
__device__ float rope_at_4(unsigned int * v0, unsigned int v1, unsigned int v2, unsigned int v3){
    unsigned int v4;
    v4 = v3 % 2u;
    unsigned int v5;
    v5 = v3 - v4;
    unsigned int v6;
    v6 = rope_base_5(v0);
    unsigned int v7;
    v7 = dim_of_9(v0);
    unsigned int v8;
    v8 = v2 * v7;
    unsigned int v9;
    v9 = v6 + v8;
    unsigned int v10;
    v10 = v9 + v5;
    float v11;
    v11 = weight_12(v0, v10);
    unsigned int v12;
    v12 = v10 + 1u;
    float v13;
    v13 = weight_12(v0, v12);
    float v14;
    v14 = proj_13(v0, v1, v2, v5);
    unsigned int v15;
    v15 = v5 + 1u;
    float v16;
    v16 = proj_13(v0, v1, v2, v15);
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
__device__ unsigned int wk_base_21(unsigned int * v0){
    unsigned int v1;
    v1 = wq_base_6(v0);
    unsigned int v2;
    v2 = 2u;
    unsigned int v3;
    v3 = word_8(v0, v2);
    unsigned int v4;
    v4 = dim_of_9(v0);
    unsigned int v5;
    v5 = v3 * v4;
    unsigned int v6;
    v6 = dim_of_9(v0);
    unsigned int v7;
    v7 = v5 * v6;
    unsigned int v8;
    v8 = v1 + v7;
    return v8;
}
__device__ float score_dot_20(unsigned int * v0, unsigned int v1, unsigned int v2, float v3){
    while (1) {
        unsigned int v4;
        v4 = hs_of_11(v0);
        bool v5;
        v5 = v2 == v4;
        if (v5){
            return v3;
        } else {
            unsigned int v6;
            v6 = wq_base_6(v0);
            unsigned int v7;
            v7 = 1u;
            float v8;
            v8 = rope_at_4(v0, v6, v7, v2);
            unsigned int v9;
            v9 = wk_base_21(v0);
            float v10;
            v10 = rope_at_4(v0, v9, v1, v2);
            unsigned int v11;
            v11 = v2 + 1u;
            float v12;
            v12 = fmaf(v8, v10, v3);
            {
                unsigned int * tmp12 = v0;
                unsigned int tmp13 = v1;
                unsigned int tmp14 = v11;
                float tmp15 = v12;
                v0 = tmp12;
                v1 = tmp13;
                v2 = tmp14;
                v3 = tmp15;
            }
            continue;
        }
    }
}
__device__ float score_19(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = hs_of_11(v0);
    unsigned int v3;
    v3 = 0u;
    float v4;
    v4 = 0.0f;
    float v5;
    v5 = score_dot_20(v0, v1, v3, v4);
    float v6;
    v6 = v5 / sqrtf((float)v2);
    return v6;
}
__device__ float att_of_18(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = 0u;
    float v3;
    v3 = score_19(v0, v2);
    unsigned int v4;
    v4 = 1u;
    float v5;
    v5 = score_19(v0, v4);
    bool v6;
    v6 = v3 > v5;
    float v7;
    if (v6){
        v7 = v3;
    } else {
        v7 = v5;
    }
    float v8;
    v8 = v3 - v7;
    float v9;
    v9 = expf(v8);
    float v10;
    v10 = v5 - v7;
    float v11;
    v11 = expf(v10);
    float v12;
    v12 = v9 + v11;
    bool v13;
    v13 = v1 == 0u;
    if (v13){
        float v14;
        v14 = v9 / v12;
        return v14;
    } else {
        float v15;
        v15 = v11 / v12;
        return v15;
    }
}
__device__ unsigned int wv_base_23(unsigned int * v0){
    unsigned int v1;
    v1 = wk_base_21(v0);
    unsigned int v2;
    v2 = 2u;
    unsigned int v3;
    v3 = word_8(v0, v2);
    unsigned int v4;
    v4 = dim_of_9(v0);
    unsigned int v5;
    v5 = v3 * v4;
    unsigned int v6;
    v6 = kv_dim_of_10(v0);
    unsigned int v7;
    v7 = v5 * v6;
    unsigned int v8;
    v8 = v1 + v7;
    return v8;
}
__device__ float out_of_22(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = 0u;
    float v3;
    v3 = att_of_18(v0, v2);
    unsigned int v4;
    v4 = 1u;
    float v5;
    v5 = att_of_18(v0, v4);
    unsigned int v6;
    v6 = wv_base_23(v0);
    unsigned int v7;
    v7 = 0u;
    float v8;
    v8 = proj_13(v0, v6, v7, v1);
    unsigned int v9;
    v9 = wv_base_23(v0);
    unsigned int v10;
    v10 = 1u;
    float v11;
    v11 = proj_13(v0, v9, v10, v1);
    float v12;
    v12 = fmaf(v3, v8, 0.0f);
    float v13;
    v13 = fmaf(v5, v11, v12);
    return v13;
}
__device__ float lane_value_3(unsigned int * v0, unsigned int v1){
    unsigned int v2;
    v2 = dim_of_9(v0);
    unsigned int v3;
    v3 = kv_dim_of_10(v0);
    bool v4;
    v4 = v1 < v2;
    if (v4){
        unsigned int v5;
        v5 = wq_base_6(v0);
        unsigned int v6;
        v6 = 1u;
        return rope_at_4(v0, v5, v6, v1);
    } else {
        unsigned int v8;
        v8 = v2 + v3;
        bool v9;
        v9 = v1 < v8;
        if (v9){
            unsigned int v10;
            v10 = wk_base_21(v0);
            unsigned int v11;
            v11 = 1u;
            unsigned int v12;
            v12 = v1 - v2;
            return rope_at_4(v0, v10, v11, v12);
        } else {
            unsigned int v14;
            v14 = v8 + 2u;
            bool v15;
            v15 = v1 < v14;
            if (v15){
                unsigned int v16;
                v16 = v1 - v2;
                unsigned int v17;
                v17 = v16 - v3;
                return att_of_18(v0, v17);
            } else {
                unsigned int v19;
                v19 = v1 - v2;
                unsigned int v20;
                v20 = v19 - v3;
                unsigned int v21;
                v21 = v20 - 2u;
                return out_of_22(v0, v21);
            }
        }
    }
}
__device__ void lane_body_2(int * v0, unsigned int * v1, unsigned int v2){
    unsigned int v3;
    v3 = threadIdx.x + blockIdx.x * blockDim.x;
    bool v4;
    v4 = v3 < v2;
    if (v4){
        float v5;
        v5 = lane_value_3(v1, v3);
        v0[v3] = __float_as_int(v5);
        return ;
    } else {
        return ;
    }
}
extern "C" __global__ void cuda_device_entry0(int * v0, unsigned int * v1, unsigned int v2) {
    spiral_arena_enter();
    return lane_body_2(v0, v1, v2);
}
void launch_1(int * v0, unsigned int * v1, unsigned int v2){
    auto kernel = cuda_device_entry0;
    cudaLaunchConfig_t v3 = {0};
    v3.gridDim = (v2 + 63) / 64;
    v3.blockDim = 64;
    printf("cuda_attn launch %s", cudaGetErrorString(cudaLaunchKernelEx(&v3, kernel, v0, v1, v2)));
    putchar(10);
    printf("cuda_attn sync %s", cudaGetErrorString(cudaDeviceSynchronize()));
    putchar(10);
    return ;
}
void run_attn_0(unsigned int v0){
    unsigned int * v1 = nullptr;
    FILE * f = fopen(getenv("MATVEC_BIN"), "rb"); if (f == NULL) exit(4); fseek(f, 0, SEEK_END);
    long n = ftell(f); fseek(f, 0, SEEK_SET); if (cudaMallocManaged(&v1, n)) exit(5);
    if (fread(v1, 1, n, f) < (size_t)n) exit(6); fclose(f);
    int * v2 = nullptr;
    if (cudaMallocManaged(&v2, v0 * sizeof(int))) exit(3);
    launch_1(v2, v1, v0);
    for (unsigned int i = 0; i < v0; i++) { printf("lane %u: %d", i, v2[i]); putchar(10); };
    cudaFree(v2); cudaFree(v1);
    return ;
}
void cuda_host_entry0() {
    unsigned int v0;
    v0 = 106u;
    return run_attn_0(v0);
}
