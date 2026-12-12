#include <stdbool.h>
#ifdef _WIN32
#include <windows.h>
static void * spiral_cu_lib(void) { return (void *)LoadLibraryA("nvcuda.dll"); }
#endif
#ifdef _WIN32
static void * spiral_cu_sym(void * h, const char * n) { return (void *)GetProcAddress((HMODULE)h, n); }
#endif
#ifndef _WIN32
#include <dlfcn.h>
static void * spiral_cu_lib(void) { return dlopen("libcuda.so.1", RTLD_NOW); }
#endif
#ifndef _WIN32
static void * spiral_cu_sym(void * h, const char * n) { return dlsym(h, n); }
#endif
typedef int (*spiral_cu_init)(unsigned); typedef int (*spiral_cu_get)(int *, int);
typedef int (*spiral_cu_attr)(int *, int, int);
static int spiral_cu_ready(void * h) { spiral_cu_init i = (spiral_cu_init)spiral_cu_sym(h, "cuInit"); return i && !i(0); }
static int spiral_cu_device(void * h, int o) { spiral_cu_get g = (spiral_cu_get)spiral_cu_sym(h, "cuDeviceGet"); int d = -1; return spiral_cu_ready(h) && g && !g(&d, o) ? d : -1; }
static spiral_cu_attr spiral_cu_attr_fn(void * h) { return (spiral_cu_attr)spiral_cu_sym(h, "cuDeviceGetAttribute"); }
static int spiral_cu_find(void ** h, int o) { *h = spiral_cu_lib(); return *h ? spiral_cu_device(*h, o) : -1; }
static int spiral_cu_ask(spiral_cu_attr f, int a, int d) { int v = -1; return f && !f(&v, a, d) ? v : -1; }
static int spiral_cu_attribute(int o, int a) { void * h = 0; int d = spiral_cu_find(&h, o); return spiral_cu_ask(d < 0 ? 0 : spiral_cu_attr_fn(h), a, d); }
#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
static char spiral_format_buffer[64];
static inline uint32_t spiral_format_i64(long long x) { return (uint32_t)snprintf(spiral_format_buffer, sizeof spiral_format_buffer, "%lld", x) + 1u; }
typedef struct {
    int tag;
    union {
        struct {
            int32_t v0;
            int32_t v1;
            int32_t v2;
            int32_t v3;
            int32_t v4;
            int32_t v5;
            int32_t v6;
        } case0; // Some
    };
} US_option_t;
typedef struct {
    int refc;
    uint32_t len;
    char ptr[];
} Array0;
typedef Array0 String;
typedef struct {
    int refc;
    String * v0;
} Mut0;
static inline void US_option_t_incref_body(US_option_t * x){
    switch (x->tag) {
    }
}
static inline void US_option_t_decref_body(US_option_t * x){
    switch (x->tag) {
    }
}
void US_option_t_incref(US_option_t * x){ US_option_t_incref_body(x); }
void US_option_t_decref(US_option_t * x){ US_option_t_decref_body(x); }
US_option_t US_option_t_Some(int32_t v0, int32_t v1, int32_t v2, int32_t v3, int32_t v4, int32_t v5, int32_t v6) { // Some
    US_option_t x;
    x.tag = 0;
    x.case0.v0 = v0; x.case0.v1 = v1; x.case0.v2 = v2; x.case0.v3 = v3; x.case0.v4 = v4; x.case0.v5 = v5; x.case0.v6 = v6;
    return x;
}
US_option_t US_option_t_None() { // None
    US_option_t x;
    x.tag = 1;
    return x;
}
static inline void ArrayDecrefBody0(Array0 * x){
    (void)x;
}
static void ArrayDecref0(Array0 * x){
    if (x != NULL && --(x->refc) == 0) { ArrayDecrefBody0(x); free(x); }
}
static Array0 * ArrayCreate0(uint32_t len, bool init_at_zero){
    uint32_t size = sizeof(Array0) + sizeof(char) * len;
    Array0 * x = malloc(size);
    if (init_at_zero) { memset(x,0,size); }
    x->refc = 1;
    x->len = len;
    return x;
}
static Array0 * ArrayLit0(uint32_t len, char * ptr){
    Array0 * x = ArrayCreate0(len, false);
    memcpy(x->ptr, ptr, sizeof(char) * len);
    return x;
}
static inline void StringDecref(String * x){
    return ArrayDecref0(x);
}
static inline String * StringLit(uint32_t len, char * ptr){
    return ArrayLit0(len, ptr);
}
static inline void MutDecrefBody0(Mut0 * x){
    StringDecref(x->v0);
}
static void MutDecref0(Mut0 * x){
    if (x != NULL && --(x->refc) == 0) { MutDecrefBody0(x); free(x); }
}
static Mut0 * MutCreate0(String * v0){
    Mut0 * x = malloc(sizeof(Mut0));
    x->refc = 1;
    x->v0 = v0;
    return x;
}
static inline String * StringConcat(const char * left, uint32_t left_len, const char * right, uint32_t right_len){
    String * result = ArrayCreate0(left_len + right_len + 1, false);
    memcpy(result->ptr, left, left_len);
    memcpy(result->ptr + left_len, right, right_len);
    result->ptr[left_len + right_len] = '\0';
    return result;
}
static inline void AssignMut0(String * * a0, String * b0){
    if ((b0) != NULL) { (b0)->refc++; }
    StringDecref(*a0);
    *a0 = b0;
}
static void method1(Mut0 * v0, String * v1){
    String * v2 = v0->v0;
    if ((v2) != NULL) { (v2)->refc++; }
    String * v3 = StringConcat(v2->ptr, v2->len - 1, v1->ptr, v1->len - 1);
    StringDecref(v1); StringDecref(v2);
    AssignMut0(&(v0->v0), v3);
    MutDecref0(v0); StringDecref(v3);
    return ;
}
static String * format_real0(int32_t v0){
    String * v1 = StringLit(1, "");
    if ((v1) != NULL) { (v1)->refc++; }
    Mut0 * v2 = MutCreate0(v1);
    StringDecref(v1);
    String * v3 = StringLit(spiral_format_i64((long long)(v0)), spiral_format_buffer);
    if ((v2) != NULL) { (v2)->refc++; } if ((v3) != NULL) { (v3)->refc++; }
    method1(v2, v3);
    StringDecref(v3);
    String * v4 = v2->v0;
    if ((v4) != NULL) { (v4)->refc++; }
    MutDecref0(v2);
    return v4;
}
static int32_t spiral_int_main(void){
    int32_t v0 = spiral_cu_attribute(0l, 16l);
    bool v1 = v0 > 0l;
    US_option_t v37;
    if (v1){
        int32_t v2 = spiral_cu_attribute(0l, 39l);
        int32_t v4 = spiral_cu_attribute(0l, 106l);
        bool v5 = v4 >= 0l;
        int32_t v20;
        if (v5){
            v20 = v4;
        } else {
            int32_t v6 = spiral_cu_attribute(0l, 75l);
            int32_t v7 = spiral_cu_attribute(0l, 76l);
            bool v8 = v6 == 3l;
            if (v8){
                v20 = 16l;
            } else {
                bool v9 = v6 == 7l;
                if (v9){
                    bool v10 = v7 == 5l;
                    if (v10){
                        v20 = 16l;
                    } else {
                        v20 = 32l;
                    }
                } else {
                    bool v12 = v6 == 8l;
                    if (v12){
                        bool v13 = v7 == 0l;
                        if (v13){
                            v20 = 32l;
                        } else {
                            bool v14 = v7 == 9l;
                            if (v14){
                                v20 = 24l;
                            } else {
                                v20 = 16l;
                            }
                        }
                    } else {
                        v20 = 32l;
                    }
                }
            }
        }
        int32_t v21 = spiral_cu_attribute(0l, 82l);
        int32_t v23 = spiral_cu_attribute(0l, 81l);
        int32_t v25 = spiral_cu_attribute(0l, 16l);
        int32_t v27 = spiral_cu_attribute(0l, 97l);
        int32_t v29 = spiral_cu_attribute(0l, 111l);
        bool v30 = v29 >= 0l;
        int32_t v34;
        if (v30){
            v34 = v29;
        } else {
            int32_t v31 = spiral_cu_attribute(0l, 75l);
            bool v32 = v31 >= 8l;
            if (v32){
                v34 = 1024l;
            } else {
                v34 = 0l;
            }
        }
        v37 = US_option_t_Some(v25, v2, v20, v21, v23, v27, v34);
    } else {
        v37 = US_option_t_None();
    }
    switch (v37.tag) {
        case 1: { // None
            String * v108 = StringLit(33, "no CUDA device: probed 0 is None");
            printf("%s\n", (v108)->ptr);
            StringDecref(v108);
            return 1l;
            break;
        }
        default: { // Some
            int32_t v38 = v37.case0.v0; int32_t v39 = v37.case0.v1; int32_t v40 = v37.case0.v2; int32_t v41 = v37.case0.v3; int32_t v42 = v37.case0.v4; int32_t v43 = v37.case0.v5; int32_t v44 = v37.case0.v6;
            String * v45 = format_real0(v38);
            String * v46 = StringConcat("device sms ", 11, v45->ptr, v45->len - 1);
            StringDecref(v45);
            String * v47 = StringConcat(v46->ptr, v46->len - 1, ", threads/sm ", 13);
            StringDecref(v46);
            String * v48 = format_real0(v39);
            String * v49 = StringConcat(v47->ptr, v47->len - 1, v48->ptr, v48->len - 1);
            StringDecref(v47); StringDecref(v48);
            String * v50 = StringConcat(v49->ptr, v49->len - 1, ", blocks/sm ", 12);
            StringDecref(v49);
            String * v51 = format_real0(v40);
            String * v52 = StringConcat(v50->ptr, v50->len - 1, v51->ptr, v51->len - 1);
            StringDecref(v50); StringDecref(v51);
            String * v53 = StringConcat(v52->ptr, v52->len - 1, ", regs/sm ", 10);
            StringDecref(v52);
            String * v54 = format_real0(v41);
            String * v55 = StringConcat(v53->ptr, v53->len - 1, v54->ptr, v54->len - 1);
            StringDecref(v53); StringDecref(v54);
            String * v56 = StringConcat(v55->ptr, v55->len - 1, ", smem/sm ", 10);
            StringDecref(v55);
            String * v57 = format_real0(v42);
            String * v58 = StringConcat(v56->ptr, v56->len - 1, v57->ptr, v57->len - 1);
            StringDecref(v56); StringDecref(v57);
            printf("%s\n", (v58)->ptr);
            StringDecref(v58);
            bool v59 = 0l <= v43;
            int32_t v70;
            if (v59){
                int32_t v60 = v39 / 64l;
                bool v61 = v44 <= 0l;
                int32_t v63;
                if (v61){
                    v63 = v40;
                } else {
                    int32_t v62 = v42 / v44;
                    v63 = v62;
                }
                bool v64 = v40 < v63;
                int32_t v65;
                if (v64){
                    v65 = v40;
                } else {
                    v65 = v63;
                }
                bool v66 = v60 < v65;
                int32_t v67;
                if (v66){
                    v67 = v60;
                } else {
                    v67 = v65;
                }
                bool v68 = v40 < v67;
                if (v68){
                    v70 = v40;
                } else {
                    v70 = v67;
                }
            } else {
                v70 = 0l;
            }
            int32_t v81;
            if (v59){
                int32_t v71 = v39 / 64l;
                bool v72 = v44 <= 0l;
                int32_t v74;
                if (v72){
                    v74 = v40;
                } else {
                    int32_t v73 = v42 / v44;
                    v74 = v73;
                }
                bool v75 = v40 < v74;
                int32_t v76;
                if (v75){
                    v76 = v40;
                } else {
                    v76 = v74;
                }
                bool v77 = v71 < v76;
                int32_t v78;
                if (v77){
                    v78 = v71;
                } else {
                    v78 = v76;
                }
                bool v79 = v40 < v78;
                if (v79){
                    v81 = v40;
                } else {
                    v81 = v78;
                }
            } else {
                v81 = 0l;
            }
            int32_t v82 = v38 * v81;
            int32_t v93;
            if (v59){
                int32_t v83 = v39 / 64l;
                bool v84 = v44 <= 0l;
                int32_t v86;
                if (v84){
                    v86 = v40;
                } else {
                    int32_t v85 = v42 / v44;
                    v86 = v85;
                }
                bool v87 = v40 < v86;
                int32_t v88;
                if (v87){
                    v88 = v40;
                } else {
                    v88 = v86;
                }
                bool v89 = v83 < v88;
                int32_t v90;
                if (v89){
                    v90 = v83;
                } else {
                    v90 = v88;
                }
                bool v91 = v40 < v90;
                if (v91){
                    v93 = v40;
                } else {
                    v93 = v90;
                }
            } else {
                v93 = 0l;
            }
            int32_t v94 = v93 * 2l;
            int32_t v95 = v94 * 32l;
            int32_t v96 = v95 * 100l;
            int32_t v97 = v96 / v39;
            String * v98 = format_real0(v70);
            String * v99 = StringConcat("blocks/sm ", 10, v98->ptr, v98->len - 1);
            StringDecref(v98);
            String * v100 = StringConcat(v99->ptr, v99->len - 1, ", grid ", 7);
            StringDecref(v99);
            String * v101 = format_real0(v82);
            String * v102 = StringConcat(v100->ptr, v100->len - 1, v101->ptr, v101->len - 1);
            StringDecref(v100); StringDecref(v101);
            String * v103 = StringConcat(v102->ptr, v102->len - 1, ", occupancy ", 12);
            StringDecref(v102);
            String * v104 = format_real0(v97);
            String * v105 = StringConcat(v103->ptr, v103->len - 1, v104->ptr, v104->len - 1);
            StringDecref(v103); StringDecref(v104);
            String * v106 = StringConcat(v105->ptr, v105->len - 1, "%", 1);
            StringDecref(v105);
            String * v107 = StringConcat("lanes kernel, 64 threads, registers not counted: ", 49, v106->ptr, v106->len - 1);
            StringDecref(v106);
            printf("%s\n", (v107)->ptr);
            StringDecref(v107);
            return 0l;
            break;
        }
    }
}
int32_t main(){
    int32_t spiral_result = spiral_int_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
