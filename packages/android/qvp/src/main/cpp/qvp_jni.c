/* JNI shim: ws.quran.qvp.QvpNative ↔ qvp.h (complete surface).
 * Marshalling rules: structs go to the JVM as FloatArray/IntArray records (documented per function
 * in QvpNative.kt); colours stay uint32 inside IntArray; QvpStr → String; targets/selectors come in
 * as IntArray {target, a, b, c, words...}. */
#include <jni.h>
#include <string.h>
#include <stdlib.h>
#include <math.h>
#include "qvp.h"

#define FN(name) JNIEXPORT JNICALL Java_ws_quran_qvp_QvpNative_##name
#define PG(h) ((QvpPage*)(intptr_t)(h))
#define AT(h) ((QvpAtlas*)(intptr_t)(h))

static jfloatArray floats(JNIEnv* env, const float* v, jsize n) { jfloatArray a = (*env)->NewFloatArray(env, n); if (n) (*env)->SetFloatArrayRegion(env, a, 0, n, v); return a; }
static jintArray ints(JNIEnv* env, const jint* v, jsize n) { jintArray a = (*env)->NewIntArray(env, n); if (n) (*env)->SetIntArrayRegion(env, a, 0, n, v); return a; }
static jstring utf8(JNIEnv* env, const uint8_t* p, uint32_t n) {
    /* NewStringUTF wants modified UTF-8; go through a byte[] + String(bytes, "UTF-8") for correctness */
    jbyteArray b = (*env)->NewByteArray(env, n);
    if (n) (*env)->SetByteArrayRegion(env, b, 0, n, (const jbyte*)p);
    jclass sc = (*env)->FindClass(env, "java/lang/String");
    jmethodID ctor = (*env)->GetMethodID(env, sc, "<init>", "([BLjava/lang/String;)V");
    jstring enc = (*env)->NewStringUTF(env, "UTF-8");
    jstring s = (jstring)(*env)->NewObject(env, sc, ctor, b, enc);
    (*env)->DeleteLocalRef(env, b); (*env)->DeleteLocalRef(env, enc); (*env)->DeleteLocalRef(env, sc);
    return s;
}
static jstring qstr(JNIEnv* env, QvpStr s) { return utf8(env, s.ptr, s.len); }
/* jstring → UTF-8 bytes (caller frees) */
static uint8_t* jbytes(JNIEnv* env, jstring s, uint32_t* len) {
    if (!s) { *len = 0; return NULL; }
    jclass sc = (*env)->FindClass(env, "java/lang/String");
    jmethodID gb = (*env)->GetMethodID(env, sc, "getBytes", "(Ljava/lang/String;)[B");
    jstring enc = (*env)->NewStringUTF(env, "UTF-8");
    jbyteArray b = (jbyteArray)(*env)->CallObjectMethod(env, s, gb, enc);
    jsize n = (*env)->GetArrayLength(env, b);
    uint8_t* out = (uint8_t*)malloc(n + 1);
    (*env)->GetByteArrayRegion(env, b, 0, n, (jbyte*)out);
    out[n] = 0; *len = (uint32_t)n;
    (*env)->DeleteLocalRef(env, b); (*env)->DeleteLocalRef(env, enc); (*env)->DeleteLocalRef(env, sc);
    return out;
}
static float fbits(jint v) { float f; memcpy(&f, &v, 4); return f; }
static jint ibits(float f) { jint v; memcpy(&v, &f, 4); return v; }

/* target IntArray: {target, a, b, c, words...} */
typedef struct { QvpTarget t; jint* buf; jintArray arr; } TargetIn;
static TargetIn target_in(JNIEnv* env, jintArray arr) {
    TargetIn ti; memset(&ti, 0, sizeof ti); ti.arr = arr;
    jsize n = (*env)->GetArrayLength(env, arr);
    ti.buf = (*env)->GetIntArrayElements(env, arr, NULL);
    ti.t.target = (uint8_t)ti.buf[0]; ti.t.a = ti.buf[1]; ti.t.b = ti.buf[2]; ti.t.c = ti.buf[3];
    ti.t.words = (const uint32_t*)(ti.buf + 4); ti.t.n_words = n > 4 ? n - 4 : 0;
    return ti;
}
static void target_done(JNIEnv* env, TargetIn* ti) { (*env)->ReleaseIntArrayElements(env, ti->arr, ti->buf, JNI_ABORT); }
static QvpSelector sel_in(JNIEnv* env, jintArray arr) {
    jint v[4] = {0, 0, 0, 0}; (*env)->GetIntArrayRegion(env, arr, 0, 4, v);
    QvpSelector s = { (uint8_t)v[0], (uint32_t)v[1], (uint32_t)v[2], (uint32_t)v[3] }; return s;
}
/* letter query IntArray: {text, mark, part, target, a, b, c, words...}. The scope's words point into
   the array's elements, so query_done releases them after the call. */
typedef struct { QvpLetterQuery q; jint* buf; jintArray arr; } QueryIn;
static QueryIn query_in(JNIEnv* env, jintArray arr) {
    QueryIn qi; memset(&qi, 0, sizeof qi); qi.arr = arr;
    jsize n = (*env)->GetArrayLength(env, arr);
    qi.buf = (*env)->GetIntArrayElements(env, arr, NULL);
    qi.q.text = (uint32_t)qi.buf[0]; qi.q.mark = (uint8_t)qi.buf[1]; qi.q.part = (uint8_t)qi.buf[2];
    qi.q.scope.target = (uint8_t)qi.buf[3]; qi.q.scope.a = (uint32_t)qi.buf[4]; qi.q.scope.b = (uint32_t)qi.buf[5]; qi.q.scope.c = (uint32_t)qi.buf[6];
    qi.q.scope.words = (const uint32_t*)(qi.buf + 7); qi.q.scope.n_words = n > 7 ? (uint32_t)(n - 7) : 0;
    return qi;
}
static void query_done(JNIEnv* env, QueryIn* qi) { (*env)->ReleaseIntArrayElements(env, qi->arr, qi->buf, JNI_ABORT); }
/* style ints {mode, height, ink, band, ms, layer}; floats {padX, padY, radius, seam} */
static QvpHighlightStyle hl_in(JNIEnv* env, jintArray ii, jfloatArray ff) {
    jint v[6]; jfloat f[4]; (*env)->GetIntArrayRegion(env, ii, 0, 6, v); (*env)->GetFloatArrayRegion(env, ff, 0, 4, f);
    QvpHighlightStyle s = { sizeof s, (uint8_t)v[0], (uint8_t)v[1], (uint32_t)v[2], (uint32_t)v[3], f[0], f[1], f[2], f[3], (uint32_t)v[4], v[5] }; return s;
}
static jintArray boxes_out(JNIEnv* env, const QvpBox* b, uint32_t n) {
    jint* v = (jint*)malloc(n * 8 * sizeof(jint));
    for (uint32_t i = 0; i < n; i++) { const QvpBox* x = &b[i]; jint* o = v + i * 8; o[0] = x->id; o[1] = x->line; o[2] = ibits(x->x0); o[3] = ibits(x->y0); o[4] = ibits(x->x1); o[5] = ibits(x->y1); o[6] = (jint)x->color; o[7] = ibits(x->radius); }
    jintArray a = ints(env, v, n * 8); free(v); return a;
}
/* An `(out, cap) → total` getter, complete: EXPR runs over `out` and `cap`, first into CAP0
 * records on the stack, then again into a block of the total's size when that was short.
 * `n` ends as the count in `out`. COLLECT_END frees the block. When the block cannot be had,
 * the engine is out of memory and the call aborts with a message, never reading through NULL. */
#define COLLECT(T, CAP0, out, n, EXPR) \
    T out##_first[CAP0]; T* out = out##_first; uint32_t cap = (CAP0); uint32_t n = (EXPR); \
    if (n > cap) { out = (T*)malloc((size_t)n * sizeof(T)); \
        if (!out) (*env)->FatalError(env, "qvp: out of memory for an array result"); \
        cap = n; uint32_t got_ = (EXPR); if (got_ < n) n = got_; }
#define COLLECT_END(out) do { if (out != out##_first) free(out); } while (0)

/* ───────── page ───────── */
jlong FN(pageLoad)(JNIEnv* env, jclass c, jbyteArray bytes) {
    jsize n = (*env)->GetArrayLength(env, bytes); jbyte* p = (*env)->GetByteArrayElements(env, bytes, NULL);
    QvpPage* page = qvp_page_load((const uint8_t*)p, (size_t)n);
    (*env)->ReleaseByteArrayElements(env, bytes, p, JNI_ABORT);
    return (jlong)(intptr_t)page;
}
void FN(pageFree)(JNIEnv* env, jclass c, jlong h) { qvp_page_free(PG(h)); }
jfloatArray FN(pageInfo)(JNIEnv* env, jclass c, jlong h) {
    QvpPageInfo i; qvp_page_info(PG(h), &i);
    float v[8] = { i.width, i.height, (float)i.page, (float)i.n_lines, (float)i.n_ayahs, (float)i.n_words, (float)i.n_paths, (float)i.n_decorations };
    return floats(env, v, 8);
}
jbyteArray FN(geomOps)(JNIEnv* env, jclass c, jlong h) { QvpGeometry g; qvp_geometry(PG(h), &g); jbyteArray a = (*env)->NewByteArray(env, g.ops_len); (*env)->SetByteArrayRegion(env, a, 0, g.ops_len, (const jbyte*)g.ops); return a; }
jfloatArray FN(geomPts)(JNIEnv* env, jclass c, jlong h) { QvpGeometry g; qvp_geometry(PG(h), &g); return floats(env, g.pts, g.pts_len); }
jintArray FN(geomTable)(JNIEnv* env, jclass c, jlong h) { QvpGeometry g; qvp_geometry(PG(h), &g); return ints(env, (const jint*)g.table, g.n_paths * 8); }
/* {surah, ayah, word, lineNumber, ayahIndex, lineIndex, x0, y0, x1, y1, firstPath, nPaths} */
jfloatArray FN(wordInfo)(JNIEnv* env, jclass c, jlong h, jint i) {
    QvpWordInfo w; if (!qvp_word_info(PG(h), i, &w)) return NULL;
    float v[12] = { w.surah, w.ayah, w.word, w.line_number, (float)w.ayah_index, (float)w.line_index, w.x0, w.y0, w.x1, w.y1, (float)w.first_path, (float)w.n_paths };
    return floats(env, v, 12);
}
jstring FN(wordText)(JNIEnv* env, jclass c, jlong h, jint i) { QvpWordInfo w; if (!qvp_word_info(PG(h), i, &w)) return NULL; return qstr(env, w.text); }
jstring FN(wordTextStandard)(JNIEnv* env, jclass c, jlong h, jint i) { QvpStr s; if (!qvp_word_text_standard(PG(h), i, &s)) return NULL; return qstr(env, s); }
/* 3 per: kind, side, sign (a code point) */
jintArray FN(wordSigns)(JNIEnv* env, jclass c, jlong h, jint i) {
    COLLECT(QvpSign, 8, g, n, qvp_word_signs(PG(h), (uint32_t)i, g, cap));
    jint* v = (jint*)malloc((n ? n : 1) * 3 * sizeof(jint));
    for (uint32_t k = 0; k < n; k++) { v[k*3] = (jint)g[k].kind; v[k*3+1] = (jint)g[k].side; v[k*3+2] = (jint)g[k].sign; }
    jintArray a = ints(env, v, n * 3); free(v); COLLECT_END(g); return a;
}
/* {word, index}; null when the path draws no sign */
jintArray FN(pathSign)(JNIEnv* env, jclass c, jlong h, jint path) {
    uint32_t word = 0, index = 0;
    if (!qvp_path_sign(PG(h), (uint32_t)path, &word, &index)) return NULL;
    jint v[2] = { (jint)word, (jint)index }; return ints(env, v, 2);
}
/* {surah, ayah, fragment, fragments, flags, rubuAlHizb, firstWord, nWords, ayahMarkDecoration(-1), x0, y0, x1, y1} */
jfloatArray FN(ayahInfo)(JNIEnv* env, jclass c, jlong h, jint i) {
    QvpAyahInfo a; if (!qvp_ayah_info(PG(h), i, &a)) return NULL;
    float v[13] = { a.surah, a.ayah, a.fragment, a.fragments, a.flags, a.rubu_al_hizb, (float)a.first_word, (float)a.n_words, a.ayah_mark_decoration == QVP_NONE ? -1.f : (float)a.ayah_mark_decoration, a.x0, a.y0, a.x1, a.y1 };
    return floats(env, v, 13);
}
/* {lineNumber, isHeader, firstWord, nWords, x0, y0, x1, y1, bandY0, bandY1, center} */
jfloatArray FN(lineInfo)(JNIEnv* env, jclass c, jlong h, jint i) {
    QvpLineInfo l; if (!qvp_line_info(PG(h), i, &l)) return NULL;
    float v[11] = { l.line_number, l.is_header, (float)l.first_word, (float)l.n_words, l.x0, l.y0, l.x1, l.y1, l.band_y0, l.band_y1, l.center };
    return floats(env, v, 11);
}
/* {decoration, surah, ayah, line, x0, y0, x1, y1, firstPath, nPaths} */
jfloatArray FN(decorationInfo)(JNIEnv* env, jclass c, jlong h, jint i) {
    QvpDecorationInfo d; if (!qvp_decoration_info(PG(h), i, &d)) return NULL;
    float v[10] = { d.decoration, d.surah, d.ayah, (float)d.line, d.x0, d.y0, d.x1, d.y1, (float)d.first_path, (float)d.n_paths };
    return floats(env, v, 10);
}
jstring FN(decorationText)(JNIEnv* env, jclass c, jlong h, jint i) { QvpDecorationInfo d; if (!qvp_decoration_info(PG(h), i, &d)) return NULL; return qstr(env, d.text); }
jint FN(findWord)(JNIEnv* env, jclass c, jlong h, jint s, jint a, jint w) { return qvp_find_word(PG(h), (uint32_t)s, (uint32_t)a, (uint32_t)w); }
jintArray FN(targetWords)(JNIEnv* env, jclass c, jlong h, jintArray t) {
    TargetIn ti = target_in(env, t);
    uint32_t n = qvp_target_words(PG(h), &ti.t, NULL, 0);
    uint32_t* buf = (uint32_t*)malloc((n ? n : 1) * 4); qvp_target_words(PG(h), &ti.t, buf, n);
    target_done(env, &ti); jintArray a = ints(env, (const jint*)buf, n); free(buf); return a;
}
jfloat FN(pageLineSpacing)(JNIEnv* env, jclass c, jlong h) { return qvp_page_line_spacing(PG(h)); }
/* {lines, lineSpacing} */
jfloatArray FN(pageGrid)(JNIEnv* env, jclass c, jlong h) { QvpGrid g; qvp_page_grid(PG(h), &g); float v[2] = { (float)g.n_lines, g.line_spacing }; return floats(env, v, 2); }

/* ───────── metadata ───────── */
jint FN(surahCount)(JNIEnv* env, jclass c, jlong h) { return (jint)qvp_surah_count(PG(h)); }
/* {number, ayahCount, hasSurahHeader, hasBasmalah, place, surahHeaderDecoration(-1)} */
jfloatArray FN(surahNums)(JNIEnv* env, jclass c, jlong h, jint i) {
    QvpSurah s; if (!qvp_surah_at(PG(h), i, &s)) return NULL;
    float v[6] = { s.number, s.ayah_count, s.has_surah_header, s.has_basmalah, s.place, s.surah_header_decoration == QVP_NONE ? -1.f : (float)s.surah_header_decoration };
    return floats(env, v, 6);
}
jobjectArray FN(surahNames)(JNIEnv* env, jclass c, jlong h, jint i) {
    QvpSurah s; if (!qvp_surah_at(PG(h), i, &s)) return NULL;
    jobjectArray arr = (*env)->NewObjectArray(env, 3, (*env)->FindClass(env, "java/lang/String"), NULL);
    (*env)->SetObjectArrayElement(env, arr, 0, qstr(env, s.arabic)); (*env)->SetObjectArrayElement(env, arr, 1, qstr(env, s.latin)); (*env)->SetObjectArrayElement(env, arr, 2, qstr(env, s.english));
    return arr;
}
/* 6 per: division, line, number, surah, ayah, ayahIndex */
jintArray FN(divisions)(JNIEnv* env, jclass c, jlong h) {
    COLLECT(QvpDivision, 64, d, n, qvp_divisions(PG(h), d, cap));
    jint* v = (jint*)malloc((n ? n : 1) * 6 * sizeof(jint)); for (uint32_t i = 0; i < n; i++) { v[i*6] = d[i].division; v[i*6+1] = d[i].line; v[i*6+2] = d[i].number; v[i*6+3] = d[i].surah; v[i*6+4] = d[i].ayah; v[i*6+5] = (jint)d[i].ayah_index; }
    jintArray a = ints(env, v, n * 6); free(v); COLLECT_END(d); return a;
}
/* 11 per: decoration, surah, line, x0, y0, x1, y1, titleX0, titleY0, titleX1, titleY1 */
static jfloatArray surah_headers(JNIEnv* env, jlong h, int view) {
    COLLECT(QvpSurahHeader, 32, g, n, view ? qvp_surah_headers_view(PG(h), g, cap) : qvp_surah_headers(PG(h), g, cap));
    jfloat* v = (jfloat*)malloc((n ? n : 1) * 11 * sizeof(jfloat));
    for (uint32_t i = 0; i < n; i++) {
        jfloat* o = v + i * 11;
        o[0] = (float)g[i].decoration; o[1] = (float)g[i].surah; o[2] = (float)g[i].line;
        o[3] = g[i].x0; o[4] = g[i].y0; o[5] = g[i].x1; o[6] = g[i].y1;
        o[7] = g[i].title_x0; o[8] = g[i].title_y0; o[9] = g[i].title_x1; o[10] = g[i].title_y1;
    }
    jfloatArray a = floats(env, v, n * 11); free(v); COLLECT_END(g); return a;
}
jfloatArray FN(surahHeaders)(JNIEnv* env, jclass c, jlong h) { return surah_headers(env, h, 0); }
jfloatArray FN(surahHeadersView)(JNIEnv* env, jclass c, jlong h) { return surah_headers(env, h, 1); }
/* 9 per: decoration, surah, ayah, line, cx, cy, r, ornamentPath(-1), ayahNumberPath(-1) */
static jfloatArray ayah_marks(JNIEnv* env, jlong h, int view) {
    COLLECT(QvpAyahMark, 128, m, n, view ? qvp_ayah_marks_view(PG(h), m, cap) : qvp_ayah_marks(PG(h), m, cap));
    float* v = (float*)malloc((n ? n : 1) * 9 * sizeof(float));
    for (uint32_t i = 0; i < n; i++) { float* o = v + i * 9; o[0] = (float)m[i].decoration; o[1] = m[i].surah; o[2] = m[i].ayah; o[3] = (float)m[i].line; o[4] = m[i].cx; o[5] = m[i].cy; o[6] = m[i].r; o[7] = m[i].ornament_path == QVP_NONE ? -1.f : (float)m[i].ornament_path; o[8] = m[i].ayah_number_path == QVP_NONE ? -1.f : (float)m[i].ayah_number_path; }
    jfloatArray a = floats(env, v, n * 9); free(v); COLLECT_END(m); return a;
}
jfloatArray FN(ayahMarks)(JNIEnv* env, jclass c, jlong h) { return ayah_marks(env, h, 0); }
jfloatArray FN(ayahMarksView)(JNIEnv* env, jclass c, jlong h) { return ayah_marks(env, h, 1); }
/* 8 per: decoration, surah, ayah, juz, hizb, nisf, rubuAlHizb, rubuAlHizbInHizb */
jintArray FN(rosettes)(JNIEnv* env, jclass c, jlong h) {
    COLLECT(QvpRosette, 32, r, n, qvp_rosettes(PG(h), r, cap));
    jint* v = (jint*)malloc((n ? n : 1) * 8 * sizeof(jint)); for (uint32_t i = 0; i < n; i++) { jint* o = v + i * 8; o[0] = (jint)r[i].decoration; o[1] = r[i].surah; o[2] = r[i].ayah; o[3] = r[i].juz; o[4] = r[i].hizb; o[5] = r[i].nisf; o[6] = r[i].rubu_al_hizb; o[7] = r[i].rubu_al_hizb_in_hizb; }
    jintArray a = ints(env, v, n * 8); free(v); COLLECT_END(r); return a;
}
/* 4 per: decoration, surah, ayah, signPath */
jintArray FN(sajdahs)(JNIEnv* env, jclass c, jlong h) {
    COLLECT(QvpSajdah, 16, s, n, qvp_sajdahs(PG(h), s, cap));
    jint* v = (jint*)malloc((n ? n : 1) * 4 * sizeof(jint)); for (uint32_t i = 0; i < n; i++) { v[i*4] = (jint)s[i].decoration; v[i*4+1] = s[i].surah; v[i*4+2] = s[i].ayah; v[i*4+3] = (jint)s[i].sign_path; }
    jintArray a = ints(env, v, n * 4); free(v); COLLECT_END(s); return a;
}
jintArray FN(ayahKeys)(JNIEnv* env, jclass c, jlong h) {
    COLLECT(uint32_t, 512, k, n, qvp_ayah_keys(PG(h), k, cap));
    jintArray a = ints(env, (const jint*)k, n); COLLECT_END(k); return a;
}
jintArray FN(ayahWordCount)(JNIEnv* env, jclass c, jlong h, jint s, jint a) { uint8_t is_complete = 0; uint32_t n = qvp_ayah_word_count(PG(h), (uint32_t)s, (uint32_t)a, &is_complete); jint v[2] = { (jint)n, (jint)is_complete }; return ints(env, v, 2); }
jintArray FN(reciteMap)(JNIEnv* env, jclass c, jlong h, jint s, jint a, jint nseg) {
    /* -1 is a mismatch, else the total: COLLECT over the count once it is known to be one */
    int32_t probe = qvp_recite_map(PG(h), (uint32_t)s, (uint32_t)a, (uint32_t)nseg, NULL, 0);
    if (probe < 0) return NULL;
    COLLECT(uint32_t, 4096, buf, n, (uint32_t)qvp_recite_map(PG(h), (uint32_t)s, (uint32_t)a, (uint32_t)nseg, buf, cap));
    jintArray r = ints(env, (const jint*)buf, n); COLLECT_END(buf); return r;
}
jstring FN(wordLabel)(JNIEnv* env, jclass c, jlong h, jint i) { QvpStr s; qvp_word_label(PG(h), i, &s); return qstr(env, s); }
jstring FN(ayahLabel)(JNIEnv* env, jclass c, jlong h, jint i) { QvpStr s; qvp_ayah_label(PG(h), i, &s); return qstr(env, s); }

/* ───────── text & search ───────── */
jstring FN(text)(JNIEnv* env, jclass c, jlong h, jintArray t, jboolean standard, jboolean signs, jstring wsep, jstring lsep) {
    TargetIn ti = target_in(env, t); uint32_t wn, ln; uint8_t* w = jbytes(env, wsep, &wn); uint8_t* l = jbytes(env, lsep, &ln);
    QvpStr s; qvp_text(PG(h), &ti.t, standard ? 1 : 0, signs ? 1 : 0, w, wn, l, ln, &s);
    jstring r = qstr(env, s); free(w); free(l); target_done(env, &ti); return r;
}
/* 3 per: word, index, isLooseMatch */
jintArray FN(search)(JNIEnv* env, jclass c, jlong h, jstring q, jint mode, jboolean normalize, jboolean looseMatch, jint limit) {
    uint32_t qn; uint8_t* qb = jbytes(env, q, &qn);
    COLLECT(QvpMatch, 1024, m, n, qvp_search(PG(h), qb, qn, (uint8_t)mode, normalize ? 1 : 0, looseMatch ? 1 : 0, (uint32_t)limit, m, cap)); free(qb);
    jint* v = (jint*)malloc((n ? n : 1) * 3 * sizeof(jint)); for (uint32_t i = 0; i < n; i++) { v[i*3] = (jint)m[i].word; v[i*3+1] = (jint)m[i].index; v[i*3+2] = (jint)m[i].is_loose_match; }
    jintArray a = ints(env, v, n * 3); free(v); COLLECT_END(m); return a;
}
jstring FN(arabic)(JNIEnv* env, jclass c, jint op, jstring in) { uint32_t n; uint8_t* b = jbytes(env, in, &n); QvpStr s; qvp_arabic((uint8_t)op, b, n, &s); jstring r = qstr(env, s); free(b); return r; }
jstring FN(citation)(JNIEnv* env, jclass c, jlong h, jintArray words) {
    jsize n = (*env)->GetArrayLength(env, words); jint* w = (*env)->GetIntArrayElements(env, words, NULL);
    QvpStr s; qvp_citation(PG(h), (const uint32_t*)w, (uint32_t)n, &s); (*env)->ReleaseIntArrayElements(env, words, w, JNI_ABORT); return qstr(env, s);
}
/* ───────── letters ───────── */
/* Each struct is read field by field, so the 32-bit and the 64-bit ABIs are right as the header lays them out.
   QVP_NONE reaches the JVM as -1. */
jint FN(attachLetters)(JNIEnv* env, jclass c, jlong h, jbyteArray bytes) {
    jsize n = (*env)->GetArrayLength(env, bytes); jbyte* p = (*env)->GetByteArrayElements(env, bytes, NULL);
    jint r = qvp_attach_letters(PG(h), (const uint8_t*)p, (uint32_t)n); (*env)->ReleaseByteArrayElements(env, bytes, p, JNI_ABORT); return r;
}
jboolean FN(hasLetters)(JNIEnv* env, jclass c, jlong h) { return qvp_has_letters(PG(h)) ? JNI_TRUE : JNI_FALSE; }
jint FN(letterCount)(JNIEnv* env, jclass c, jlong h, jint w) { return (jint)qvp_letter_count(PG(h), (uint32_t)w); }
/* {word, index, at, text, nMembers, nMarks, moreAt, nMoreAt, x0, y0, x1, y1 (float bits), hasInk}; null when there is no such letter */
jintArray FN(letterInfo)(JNIEnv* env, jclass c, jlong h, jint w, jint l) {
    QvpLetterInfo i; if (!qvp_letter_info(PG(h), (uint32_t)w, (uint32_t)l, &i)) return NULL;
    jint v[13] = { (jint)i.word, (jint)i.index, (jint)i.at, (jint)i.text, (jint)i.n_members, (jint)i.n_marks, (jint)i.more_at, (jint)i.n_more_at,
                   ibits(i.x0), ibits(i.y0), ibits(i.x1), ibits(i.y1), (jint)i.has_ink };
    return ints(env, v, 13);
}
/* 5 per member: path, at, mark, isBody, isCut */
jintArray FN(letterMembers)(JNIEnv* env, jclass c, jlong h, jint w, jint l) {
    COLLECT(QvpLetterMember, 32, m, n, qvp_letter_members(PG(h), (uint32_t)w, (uint32_t)l, m, cap));
    jint* v = (jint*)malloc((n ? n : 1) * 5 * sizeof(jint));
    for (uint32_t i = 0; i < n; i++) { jint* o = v + i * 5; o[0] = (jint)m[i].path; o[1] = (jint)m[i].at; o[2] = (jint)m[i].mark; o[3] = (jint)m[i].is_body; o[4] = (jint)m[i].is_cut; }
    jintArray a = ints(env, v, n * 5); free(v); COLLECT_END(m); return a;
}
/* {letter, at, sign}; null when the path has no letter role */
jintArray FN(pathLetter)(JNIEnv* env, jclass c, jlong h, jint path) {
    uint32_t letter = QVP_NONE, at = QVP_NONE, sign = QVP_NONE;
    if (!qvp_path_letter(PG(h), (uint32_t)path, &letter, &at, &sign)) return NULL;
    jint v[3] = { (jint)letter, (jint)at, (jint)sign }; return ints(env, v, 3);
}
/* the letter's index, -1 when no letter has that offset */
jint FN(letterAtOffset)(JNIEnv* env, jclass c, jlong h, jint w, jint at) {
    uint32_t letter = QVP_NONE;
    return qvp_letter_at_offset(PG(h), (uint32_t)w, (uint32_t)at, &letter) ? (jint)letter : -1;
}
/* {word, letter} pairs */
jintArray FN(findLetters)(JNIEnv* env, jclass c, jlong h, jintArray query) {
    QueryIn qi = query_in(env, query);
    COLLECT(uint32_t, 512, out, n, qvp_find_letters(PG(h), &qi.q, out, cap / 2) * 2);
    query_done(env, &qi);
    jintArray a = ints(env, (const jint*)out, (jsize)n); COLLECT_END(out); return a;
}

/* ───────── hit testing ───────── */
/* {word(-1), path(-1), decoration(-1), line, sign(-1), distance, is_exact}: the one hit shape for every hit test */
static jfloatArray hit_out(JNIEnv* env, int ok, QvpHit* h) {
    if (!ok) return NULL; float v[7] = { h->word == QVP_NONE ? -1.f : (float)h->word, h->path == QVP_NONE ? -1.f : (float)h->path, h->decoration == QVP_NONE ? -1.f : (float)h->decoration, (float)h->line, h->sign == QVP_NONE ? -1.f : (float)h->sign, h->distance, (float)h->is_exact }; return floats(env, v, 7);
}
jfloatArray FN(hitTestExact)(JNIEnv* env, jclass c, jlong h, jfloat x, jfloat y) { QvpHit r; return hit_out(env, qvp_hit_test_exact(PG(h), x, y, &r), &r); }
jfloatArray FN(hitTestExactView)(JNIEnv* env, jclass c, jlong h, jfloat x, jfloat y) { QvpHit r; return hit_out(env, qvp_hit_test_exact_view(PG(h), x, y, &r), &r); }
jfloatArray FN(hitTest)(JNIEnv* env, jclass c, jlong h, jfloat x, jfloat y, jfloat maxDist, jfloat gapBias, jboolean preferExact) { QvpHitOptions o = { sizeof o, maxDist, gapBias, preferExact ? 1u : 0u, { 0 } }; QvpHit r; return hit_out(env, qvp_hit_test(PG(h), x, y, &o, &r), &r); }
jfloatArray FN(hitTestView)(JNIEnv* env, jclass c, jlong h, jfloat x, jfloat y, jfloat maxDist, jfloat gapBias, jboolean preferExact) { QvpHitOptions o = { sizeof o, maxDist, gapBias, preferExact ? 1u : 0u, { 0 } }; QvpHit r; return hit_out(env, qvp_hit_test_view(PG(h), x, y, &o, &r), &r); }
/* 7 per: line, lineNumber, y0, y1, mid, inkY0, inkY1 */
jfloatArray FN(lineBands)(JNIEnv* env, jclass c, jlong h) {
    COLLECT(QvpLineBand, 64, b, n, qvp_line_bands(PG(h), b, cap));
    float* v = (float*)malloc((n ? n : 1) * 7 * sizeof(float)); for (uint32_t i = 0; i < n; i++) { float* o = v + i * 7; o[0] = (float)b[i].line; o[1] = (float)b[i].line_number; o[2] = b[i].y0; o[3] = b[i].y1; o[4] = b[i].mid; o[5] = b[i].ink_y0; o[6] = b[i].ink_y1; }
    jfloatArray a = floats(env, v, n * 7); free(v); COLLECT_END(b); return a;
}
/* 10 per: word, line, x0, y0, x1, y1, inkX0, inkY0, inkX1, inkY1 */
static jfloatArray hit_areas(JNIEnv* env, jlong h, jfloat gapBias, int view) {
    uint32_t (*fn)(const QvpPage*, float, QvpHitArea*, uint32_t) = view ? qvp_hit_areas_view : qvp_hit_areas;
    uint32_t n = fn(PG(h), gapBias, NULL, 0); QvpHitArea* b = (QvpHitArea*)malloc((n ? n : 1) * sizeof(QvpHitArea)); fn(PG(h), gapBias, b, n);
    float* v = (float*)malloc((n ? n : 1) * 10 * sizeof(float));
    for (uint32_t i = 0; i < n; i++) { float* o = v + i * 10; o[0] = (float)b[i].word; o[1] = (float)b[i].line; o[2] = b[i].x0; o[3] = b[i].y0; o[4] = b[i].x1; o[5] = b[i].y1; o[6] = b[i].ink_x0; o[7] = b[i].ink_y0; o[8] = b[i].ink_x1; o[9] = b[i].ink_y1; }
    jfloatArray a = floats(env, v, n * 10); free(v); free(b); return a;
}
jfloatArray FN(hitAreas)(JNIEnv* env, jclass c, jlong h, jfloat gapBias) { return hit_areas(env, h, gapBias, 0); }
jfloatArray FN(hitAreasView)(JNIEnv* env, jclass c, jlong h, jfloat gapBias) { return hit_areas(env, h, gapBias, 1); }
/* {word, letter(-1), path, at(-1), line, sign(-1), distance (float bits), mark, isExact, isBody}; null when there is no hit */
static jintArray letter_hit_out(JNIEnv* env, int ok, const QvpLetterHit* r) {
    if (!ok) return NULL;
    jint v[10] = { (jint)r->word, (jint)r->letter, (jint)r->path, (jint)r->at, (jint)r->line, (jint)r->sign, ibits(r->distance), (jint)r->mark, (jint)r->is_exact, (jint)r->is_body };
    return ints(env, v, 10);
}
jintArray FN(hitTestLetter)(JNIEnv* env, jclass c, jlong h, jfloat x, jfloat y, jfloat maxDist, jfloat gapBias, jboolean preferExact) {
    QvpHitOptions o = { sizeof o, maxDist, gapBias, preferExact ? 1u : 0u, { 0 } }; QvpLetterHit r; return letter_hit_out(env, qvp_hit_test_letter(PG(h), x, y, &o, &r), &r);
}
jintArray FN(hitTestLetterView)(JNIEnv* env, jclass c, jlong h, jfloat x, jfloat y, jfloat maxDist, jfloat gapBias, jboolean preferExact) {
    QvpHitOptions o = { sizeof o, maxDist, gapBias, preferExact ? 1u : 0u, { 0 } }; QvpLetterHit r; return letter_hit_out(env, qvp_hit_test_letter_view(PG(h), x, y, &o, &r), &r);
}

/* ───────── layout ───────── */
/* spec {vw, vh, padTop, padBottom, padLeft, padRight, lineSpacing, fillHeight, gridLines, cropLeft,
   cropRight, maxAspectSlack} and, when the array carries them, the reflow seven:
   {zoom, fill, breaks, gaps, wordGap, maxStretch, relax}, bannerZoom, surahHeaderFrames and keepSurround.
   A shorter array is a page as printed and keeps native surah frames. */
static QvpLayoutSpec layout_spec(JNIEnv* env, jfloatArray spec) {
    jfloat f[22] = { 0 };
    jsize n = (*env)->GetArrayLength(env, spec);
    if (n > 22) n = 22;
    (*env)->GetFloatArrayRegion(env, spec, 0, n, f);
    QvpLayoutSpec s = { sizeof s, f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7] > 0.5f ? 1u : 0u, (uint32_t)f[8], f[9], f[10], f[11],
                        /* reflow_zoom */ n > 12 ? f[12] : 0.0f,
                        /* fill, breaks, gaps: 255 asks the engine for its own default */
                        n > 13 ? (uint8_t)f[13] : 255u, n > 14 ? (uint8_t)f[14] : 255u, n > 15 ? (uint8_t)f[15] : 1u,
                        n > 16 ? f[16] : 1.0f, n > 17 ? f[17] : 0.0f, n > 18 ? f[18] : -1.0f,
                        /* banner_zoom: 0 leaves a banner growing with the page */ n > 19 ? f[19] : 0.0f,
                        /* surah_header_frames: native frames are on unless the host turns them off */ n > 20 ? f[20] > 0.5f : 1u, { 0 },
                        /* keep_surround */ n > 21 ? f[21] > 0.5f : 0u, { 0 } };
    return s;
}

/* ───────── the reader's pan and zoom ───────── */
/* view {scale, offsetX, offsetY} in and out */
static QvpView view_of(JNIEnv* env, jfloatArray view) {
    jfloat f[3]; (*env)->GetFloatArrayRegion(env, view, 0, 3, f);
    QvpView v = { f[0], f[1], f[2] };
    return v;
}
static jfloatArray view_out(JNIEnv* env, QvpView v) { float f[3] = { v.scale, v.offset_x, v.offset_y }; return floats(env, f, 3); }

jfloatArray FN(viewZoomAbout)(JNIEnv* env, jclass c, jfloatArray view, jfloat fx, jfloat fy, jfloat factor, jfloat min, jfloat max) {
    QvpView in = view_of(env, view), out; qvp_view_zoom_about(&in, fx, fy, factor, min, max, &out); return view_out(env, out);
}
jfloatArray FN(viewPan)(JNIEnv* env, jclass c, jfloatArray view, jfloat dx, jfloat dy) {
    QvpView in = view_of(env, view), out; qvp_view_pan(&in, dx, dy, &out); return view_out(env, out);
}
jfloatArray FN(viewClamp)(JNIEnv* env, jclass c, jfloatArray view, jfloat cw, jfloat ch, jfloat vw, jfloat vh) {
    QvpView in = view_of(env, view), out; qvp_view_clamp(&in, cw, ch, vw, vh, &out); return view_out(env, out);
}
jfloatArray FN(viewAnchor)(JNIEnv* env, jclass c, jlong h, jfloatArray view, jint word, jfloat nx, jfloat ny, jfloat toX, jfloat toY, jfloat vw, jfloat vh) {
    QvpView in = view_of(env, view), out; qvp_view_anchor(PG(h), &in, (uint32_t)word, nx, ny, toX, toY, vw, vh, &out); return view_out(env, out);
}
jfloatArray FN(viewToLayout)(JNIEnv* env, jclass c, jlong h, jfloatArray view, jfloat vx, jfloat vy) {
    QvpView in = view_of(env, view); float out[2]; qvp_view_to_layout(PG(h), &in, vx, vy, out); return floats(env, out, 2);
}
jfloatArray FN(layoutInkBand)(JNIEnv* env, jclass c, jlong h, jfloatArray view, jfloat vw, jfloat vh, jfloat max_height, jfloat max_pixels) {
    QvpView in = view_of(env, view); QvpInkBand b; qvp_layout_ink_band(PG(h), &in, vw, vh, max_height, max_pixels, &b);
    float out[2] = {b.top, b.height}; return floats(env, out, 2);
}
jint FN(viewSwipe)(JNIEnv* env, jclass c, jfloat dx, jfloat dy, jfloat vx, jfloat vy) { return qvp_view_swipe(dx, dy, vx, vy); }
/* how many pages that drag turns, in the mushaf's own right-to-left order */
jint FN(swipePages)(JNIEnv* env, jclass c, jfloat dx, jfloat dy, jfloat vx, jfloat vy) { return qvp_swipe_pages(dx, dy, vx, vy); }

/* ───────── the reader's zoom control ───────── */
/* zoom {mode, step, zoom} in and out */
static QvpZoom zoom_of(JNIEnv* env, jfloatArray zoom) {
    jfloat f[3]; (*env)->GetFloatArrayRegion(env, zoom, 0, 3, f);
    QvpZoom z = { (uint32_t)f[0], (uint32_t)f[1], f[2] };
    return z;
}
static jfloatArray zoom_out(JNIEnv* env, QvpZoom z) { float f[3] = { (float)z.mode, (float)z.step, z.zoom }; return floats(env, f, 3); }
/* a gesture's answer {mode, step, zoom, scale, offsetX, offsetY, relaid} */
static jfloatArray change_out(JNIEnv* env, QvpZoomChange c) {
    float f[7] = { (float)c.zoom.mode, (float)c.zoom.step, c.zoom.zoom, c.view.scale, c.view.offset_x, c.view.offset_y, (float)c.relaid };
    return floats(env, f, 7);
}

jfloatArray FN(zoomMode)(JNIEnv* env, jclass c, jlong h, jfloatArray spec, jfloatArray zoom, jint mode) {
    QvpLayoutSpec s = layout_spec(env, spec); QvpZoom z = zoom_of(env, zoom), out;
    qvp_zoom_mode(PG(h), &s, &z, (uint32_t)mode, &out); return zoom_out(env, out);
}
jfloatArray FN(zoomPinch)(JNIEnv* env, jclass c, jlong h, jfloatArray spec, jfloatArray zoom, jfloatArray view, jfloat factor, jfloat fx, jfloat fy) {
    QvpLayoutSpec s = layout_spec(env, spec); QvpZoom z = zoom_of(env, zoom); QvpView v = view_of(env, view); QvpZoomChange out;
    qvp_zoom_pinch(PG(h), &s, &z, &v, factor, fx, fy, &out); return change_out(env, out);
}
jfloatArray FN(zoomToStep)(JNIEnv* env, jclass c, jlong h, jfloatArray spec, jfloatArray zoom, jint step, jfloatArray view) {
    QvpLayoutSpec s = layout_spec(env, spec); QvpZoom z = zoom_of(env, zoom); QvpView v = view_of(env, view); QvpZoomChange out;
    qvp_zoom_to_step(PG(h), &s, &z, (uint32_t)step, &v, &out); return change_out(env, out);
}
/* the spec this control asks for: the same array back, with its reflow zoom in place */
jfloatArray FN(zoomSpec)(JNIEnv* env, jclass c, jlong h, jfloatArray spec, jfloatArray zoom) {
    QvpLayoutSpec s = layout_spec(env, spec); QvpZoom z = zoom_of(env, zoom); QvpLayoutSpec out = { .struct_size = sizeof out };
    qvp_zoom_spec(PG(h), &s, &z, &out);
    float f[22] = { out.viewport_w, out.viewport_h, out.pad_top, out.pad_bottom, out.pad_left, out.pad_right, out.line_spacing,
                    out.fill_height ? 1.0f : 0.0f, (float)out.grid_lines, out.crop_left, out.crop_right, out.max_aspect_slack,
                    out.reflow_zoom, (float)out.reflow_fill, (float)out.reflow_breaks, (float)out.reflow_gaps,
                    out.reflow_word_gap, out.reflow_max_stretch, out.reflow_relax, out.banner_zoom,
                    out.surah_header_frames ? 1.0f : 0.0f, out.keep_surround ? 1.0f : 0.0f };
    return floats(env, f, 22);
}
jfloatArray FN(zoomCarried)(JNIEnv* env, jclass c, jlong h, jfloatArray spec, jfloatArray zoom) {
    QvpLayoutSpec s = layout_spec(env, spec); QvpZoom z = zoom_of(env, zoom), out;
    qvp_zoom_carried(PG(h), &s, &z, &out); return zoom_out(env, out);
}
jfloat FN(zoomAtStep)(JNIEnv* env, jclass c, jlong h, jfloatArray spec, jint step) {
    QvpLayoutSpec s = layout_spec(env, spec); return qvp_zoom_at_step(PG(h), &s, (uint32_t)step);
}
jboolean FN(zoomIsZoomed)(JNIEnv* env, jclass c, jfloatArray zoom, jfloatArray view, jfloat fitScale) {
    QvpZoom z = zoom_of(env, zoom); QvpView v = view_of(env, view);
    return qvp_zoom_is_zoomed(&z, &v, fitScale) ? JNI_TRUE : JNI_FALSE;
}
jint FN(sidewaysDrag)(JNIEnv* env, jclass c, jlong h, jfloatArray zoom, jfloatArray view, jfloat fitScale) {
    QvpZoom z = zoom_of(env, zoom); QvpView v = view_of(env, view);
    return (jint)qvp_sideways_drag(PG(h), &z, &v, fitScale);
}
jfloatArray FN(zoomSteps)(JNIEnv* env, jclass c, jlong h, jfloatArray spec) {
    QvpLayoutSpec s = layout_spec(env, spec); float out[8];
    uint32_t n = qvp_zoom_steps(PG(h), &s, out, 8); if (n > 8) n = 8;
    return floats(env, out, (jsize)n);
}
jfloatArray FN(zoomLevels)(JNIEnv* env, jclass c, jlong h, jfloatArray spec, jfloatArray nominals, jfloat band) {
    QvpLayoutSpec s = layout_spec(env, spec); float out[8];
    jsize k = nominals ? (*env)->GetArrayLength(env, nominals) : 0;
    float* nv = NULL;
    if (k) { nv = (float*)malloc(k * sizeof(float)); (*env)->GetFloatArrayRegion(env, nominals, 0, k, nv); }
    uint32_t n = qvp_zoom_levels(PG(h), &s, nv, (uint32_t)k, band, out, 8);
    free(nv); if (n > 8) n = 8;
    return floats(env, out, (jsize)n);
}
/* every zoom the search weighs for one step, as {zoom, cost} pairs */
jfloatArray FN(zoomLevelCandidates)(JNIEnv* env, jclass c, jlong h, jfloatArray spec, jfloat nominal, jfloat band, jfloat floor_) {
    QvpLayoutSpec s = layout_spec(env, spec);
    float z[64], cost[64];
    uint32_t n = qvp_zoom_level_candidates(PG(h), &s, nominal, band, floor_, z, cost, 64); if (n > 64) n = 64;
    float* v = (float*)malloc(n * 2 * sizeof(float));
    for (uint32_t i = 0; i < n; i++) { v[i * 2] = z[i]; v[i * 2 + 1] = cost[i]; }
    jfloatArray a = floats(env, v, (jsize)(n * 2)); free(v); return a;
}
jfloat FN(reflowMaxZoom)(JNIEnv* env, jclass c, jlong h, jfloatArray spec) {
    QvpLayoutSpec s = layout_spec(env, spec); return qvp_reflow_max_zoom(PG(h), &s);
}

/* ───────── a reflowed page: where the ink went ───────── */
/* {path, placement} pairs, in drawing order, inside a band of the laid-out page */
jintArray FN(layoutDrawList)(JNIEnv* env, jclass c, jlong h, jfloat top, jfloat bottom) {
    uint32_t n = qvp_layout_draw_list(PG(h), top, bottom, NULL, 0);
    if (!n) return ints(env, NULL, 0);
    uint32_t* v = (uint32_t*)malloc(n * 2 * sizeof(uint32_t));
    qvp_layout_draw_list(PG(h), top, bottom, v, n);
    jintArray a = ints(env, (const jint*)v, (jsize)(n * 2)); free(v); return a;
}
/* counts up when the draw list can change with the same layout and band; 0 on a page with no letter layer */
jint FN(layoutDrawRevision)(JNIEnv* env, jclass c, jlong h) { return (jint)qvp_layout_draw_revision(PG(h)); }
/* what a draw list's placement indexes: {dx, dy, kx, ky} each */
jfloatArray FN(layoutPlacements)(JNIEnv* env, jclass c, jlong h) {
    uint32_t n = qvp_layout_placements(PG(h), NULL, 0);
    if (!n) return floats(env, NULL, 0);
    float* v = (float*)malloc(n * 4 * sizeof(float));
    qvp_layout_placements(PG(h), v, n);
    jfloatArray a = floats(env, v, (jsize)(n * 4)); free(v); return a;
}
jfloatArray FN(layoutGroups)(JNIEnv* env, jclass c, jlong h) {
    uint32_t n = qvp_layout_groups(PG(h), NULL, 0);
    if (!n) return floats(env, NULL, 0);
    float* v = (float*)malloc(n * 4 * sizeof(float));
    qvp_layout_groups(PG(h), v, n);
    jfloatArray a = floats(env, v, (jsize)(n * 4)); free(v); return a;
}
jintArray FN(layoutPathGroups)(JNIEnv* env, jclass c, jlong h) {
    uint32_t n = qvp_layout_path_groups(PG(h), NULL, 0);
    if (!n) return ints(env, NULL, 0);
    uint32_t* v = (uint32_t*)malloc(n * sizeof(uint32_t));
    qvp_layout_path_groups(PG(h), v, n);
    jintArray a = ints(env, (const jint*)v, (jsize)n); free(v); return a;
}
jintArray FN(layoutOmittedPaths)(JNIEnv* env, jclass c, jlong h) {
    uint32_t n = qvp_layout_omitted_paths(PG(h), NULL, 0);
    if (!n) return ints(env, NULL, 0);
    uint32_t* v = (uint32_t*)malloc(n * sizeof(uint32_t));
    qvp_layout_omitted_paths(PG(h), v, n);
    jintArray a = ints(env, (const jint*)v, (jsize)n); free(v); return a;
}
/* {firstPath, nPaths, dx, dy, kx, ky} each */
jfloatArray FN(layoutRepeats)(JNIEnv* env, jclass c, jlong h) {
    uint32_t n = qvp_layout_repeats(PG(h), NULL, 0);
    if (!n) return floats(env, NULL, 0);
    float* v = (float*)malloc(n * 6 * sizeof(float));
    qvp_layout_repeats(PG(h), v, n);
    jfloatArray a = floats(env, v, (jsize)(n * 6)); free(v); return a;
}
jintArray FN(layoutRowWords)(JNIEnv* env, jclass c, jlong h, jint row) {
    uint32_t n = qvp_layout_row_words(PG(h), (uint32_t)row, NULL, 0);
    if (!n) return ints(env, NULL, 0);
    uint32_t* v = (uint32_t*)malloc(n * sizeof(uint32_t));
    qvp_layout_row_words(PG(h), (uint32_t)row, v, n);
    jintArray a = ints(env, (const jint*)v, (jsize)n); free(v); return a;
}
jint FN(layoutWordRow)(JNIEnv* env, jclass c, jlong h, jint word) { return (jint)qvp_layout_word_row(PG(h), (uint32_t)word); }
/* the layout the page already has, without computing one; null when it has none */
jfloatArray FN(layoutCurrent)(JNIEnv* env, jclass c, jlong h) {
    QvpLayout l;
    if (!qvp_layout_current(PG(h), &l)) return NULL;
    jsize n = 12 + l.n_lines * 3; float* v = (float*)malloc(n * sizeof(float));
    v[0] = l.scale; v[1] = l.offset_x; v[2] = l.offset_y; v[3] = l.content_w; v[4] = l.content_h; v[5] = l.line_spacing; v[6] = (float)l.n_lines;
    v[7] = l.fit_scale; v[8] = l.fit_x; v[9] = l.fit_y; v[10] = (float)l.reflowed; v[11] = (float)l.n_rows;
    memcpy(v + 12, l.lines, l.n_lines * 3 * sizeof(float));
    jfloatArray a = floats(env, v, n); free(v); return a;
}
/* spec → {scale, offsetX, offsetY, contentW, contentH, lineSpacing, nLines, fitScale, fitX, fitY, then nLines × (dy, slotTop, slotBottom)} */
jfloatArray FN(layout)(JNIEnv* env, jclass c, jlong h, jfloatArray spec) {
    QvpLayoutSpec s = layout_spec(env, spec);
    QvpLayout l; qvp_layout(PG(h), &s, &l);
    jsize n = 10 + l.n_lines * 3; float* v = (float*)malloc(n * sizeof(float));
    v[0] = l.scale; v[1] = l.offset_x; v[2] = l.offset_y; v[3] = l.content_w; v[4] = l.content_h; v[5] = l.line_spacing; v[6] = (float)l.n_lines;
    v[7] = l.fit_scale; v[8] = l.fit_x; v[9] = l.fit_y;
    memcpy(v + 10, l.lines, l.n_lines * 3 * sizeof(float));
    jfloatArray a = floats(env, v, n); free(v); return a;
}
jfloat FN(layoutLineSpacingToFill)(JNIEnv* env, jclass c, jlong h, jfloatArray spec, jfloat max) {
    QvpLayoutSpec s = layout_spec(env, spec);
    return qvp_layout_line_spacing_to_fill(PG(h), &s, max);
}
jfloat FN(layoutWastedFraction)(JNIEnv* env, jclass c, jlong h, jfloatArray spec) {
    QvpLayoutSpec s = layout_spec(env, spec);
    return qvp_layout_wasted_fraction(PG(h), &s);
}
jfloat FN(layoutPrintedHeight)(JNIEnv* env, jclass c, jlong h, jfloatArray spec) {
    QvpLayoutSpec s = layout_spec(env, spec);
    return qvp_layout_printed_height(PG(h), &s);
}
jfloatArray FN(wordBoundsView)(JNIEnv* env, jclass c, jlong h, jint i) { float v[4]; if (!qvp_word_bounds_view(PG(h), i, v)) return NULL; return floats(env, v, 4); }

/* ───────── styles ───────── */
jint FN(styleAdd)(JNIEnv* env, jclass c, jlong h, jint layer, jintArray sel, jint rgba, jint ms) { QvpSelector s = sel_in(env, sel); return (jint)qvp_style_add(PG(h), layer, &s, (uint32_t)rgba, (uint32_t)ms); }
jint FN(styleAddTarget)(JNIEnv* env, jclass c, jlong h, jint layer, jintArray t, jint rgba, jint ms) { TargetIn ti = target_in(env, t); jint r = (jint)qvp_style_add_target(PG(h), layer, &ti.t, (uint32_t)rgba, (uint32_t)ms); target_done(env, &ti); return r; }
jint FN(styleAddLetters)(JNIEnv* env, jclass c, jlong h, jint layer, jintArray query, jint rgba, jint ms) { QueryIn qi = query_in(env, query); jint r = (jint)qvp_style_add_letters(PG(h), layer, &qi.q, (uint32_t)rgba, (uint32_t)ms); query_done(env, &qi); return r; }
jint FN(styleRemove)(JNIEnv* env, jclass c, jlong h, jint handle) { return (jint)qvp_style_remove(PG(h), (uint32_t)handle); }
jint FN(styleRecolor)(JNIEnv* env, jclass c, jlong h, jint handle, jint rgba, jint ms) { return (jint)qvp_style_recolor(PG(h), (uint32_t)handle, (uint32_t)rgba, (uint32_t)ms); }
void FN(styleClear)(JNIEnv* env, jclass c, jlong h) { qvp_style_clear(PG(h)); }
void FN(styleClearLayer)(JNIEnv* env, jclass c, jlong h, jint layer) { qvp_style_clear_layer(PG(h), layer); }
void FN(styleDefaultColor)(JNIEnv* env, jclass c, jlong h, jint rgba) { qvp_style_default_color(PG(h), (uint32_t)rgba); }
jint FN(hide)(JNIEnv* env, jclass c, jlong h, jintArray sel) { QvpSelector s = sel_in(env, sel); return (jint)qvp_style_hide(PG(h), &s); }
/* theme IntArray: {ink, diacritics, dots, waqf, sifr, ayahMark, ayahNumber, surahHeader, ms, (mark, colour)*} */
jint FN(theme)(JNIEnv* env, jclass c, jlong h, jintArray arr) {
    jsize n = (*env)->GetArrayLength(env, arr); jint* v = (*env)->GetIntArrayElements(env, arr, NULL);
    QvpTheme t = { sizeof t, (uint32_t)v[0], (uint32_t)v[1], (uint32_t)v[2], (uint32_t)v[3], (uint32_t)v[4], (uint32_t)v[5], (uint32_t)v[6], (uint32_t)v[7], (uint32_t)v[8], (const uint32_t*)(v + 9), (uint32_t)((n - 9) / 2), 0 };
    jint r = (jint)qvp_theme(PG(h), &t); (*env)->ReleaseIntArrayElements(env, arr, v, JNI_ABORT); return r;
}
jintArray FN(styleHandles)(JNIEnv* env, jclass c, jlong h) { uint32_t n = qvp_style_handles(PG(h), NULL, 0); uint32_t* b = (uint32_t*)malloc((n ? n : 1) * 4); qvp_style_handles(PG(h), b, n); jintArray a = ints(env, (const jint*)b, n); free(b); return a; }

/* ───────── clock & display list ───────── */
jboolean FN(tick)(JNIEnv* env, jclass c, jlong h, jdouble now) { return qvp_tick(PG(h), now) ? JNI_TRUE : JNI_FALSE; }
jintArray FN(colors)(JNIEnv* env, jclass c, jlong h) { QvpPageInfo i; qvp_page_info(PG(h), &i); const uint32_t* col = qvp_colors(PG(h)); return ints(env, (const jint*)col, i.n_paths); }
jintArray FN(styledPaths)(JNIEnv* env, jclass c, jlong h) { uint32_t n = qvp_styled_paths(PG(h), NULL, 0); uint32_t* b = (uint32_t*)malloc((n ? n : 1) * 8); qvp_styled_paths(PG(h), b, n); jintArray a = ints(env, (const jint*)b, n * 2); free(b); return a; }
jint FN(colorOf)(JNIEnv* env, jclass c, jlong h, jint p) { return (jint)qvp_color_of(PG(h), (uint32_t)p); }

/* ───────── highlights ───────── */
jint FN(highlight)(JNIEnv* env, jclass c, jlong h, jintArray t, jintArray si, jfloatArray sf) { TargetIn ti = target_in(env, t); QvpHighlightStyle s = hl_in(env, si, sf); jint r = (jint)qvp_highlight_add(PG(h), &ti.t, &s); target_done(env, &ti); return r; }
jboolean FN(moveHighlight)(JNIEnv* env, jclass c, jlong h, jint handle, jintArray t) { TargetIn ti = target_in(env, t); uint32_t r = qvp_highlight_move(PG(h), (uint32_t)handle, &ti.t); target_done(env, &ti); return r ? JNI_TRUE : JNI_FALSE; }
jboolean FN(restyleHighlight)(JNIEnv* env, jclass c, jlong h, jint handle, jintArray si, jfloatArray sf) { QvpHighlightStyle s = hl_in(env, si, sf); return qvp_highlight_restyle(PG(h), (uint32_t)handle, &s) ? JNI_TRUE : JNI_FALSE; }
jboolean FN(removeHighlight)(JNIEnv* env, jclass c, jlong h, jint handle) { return qvp_highlight_remove(PG(h), (uint32_t)handle) ? JNI_TRUE : JNI_FALSE; }
void FN(clearHighlights)(JNIEnv* env, jclass c, jlong h) { qvp_highlight_clear(PG(h)); }
jintArray FN(highlightHandles)(JNIEnv* env, jclass c, jlong h) {
    COLLECT(uint32_t, 1024, b, n, qvp_highlight_handles(PG(h), b, cap));
    jintArray a = ints(env, (const jint*)b, n); COLLECT_END(b); return a;
}
jintArray FN(highlightWords)(JNIEnv* env, jclass c, jlong h, jint handle) { uint32_t n = qvp_highlight_words(PG(h), (uint32_t)handle, NULL, 0); uint32_t* b = (uint32_t*)malloc((n ? n : 1) * 4); qvp_highlight_words(PG(h), (uint32_t)handle, b, n); jintArray a = ints(env, (const jint*)b, n); free(b); return a; }
/* boxes: 8 ints per box: id, line, x0, y0, x1, y1 (float bits), color, radius (float bits) */
jintArray FN(highlightBoxesView)(JNIEnv* env, jclass c, jlong h) { uint32_t n = qvp_highlight_boxes_view(PG(h), NULL, 0); QvpBox* b = (QvpBox*)malloc((n ? n : 1) * sizeof(QvpBox)); qvp_highlight_boxes_view(PG(h), b, n); jintArray a = boxes_out(env, b, n); free(b); return a; }
static jintArray word_bands(JNIEnv* env, jlong h, jintArray words, jint height, jfloat padX, jfloat padY, int view) {
    jsize n = (*env)->GetArrayLength(env, words); jint* w = (*env)->GetIntArrayElements(env, words, NULL);
    COLLECT(QvpBox, 64, b, k, view ? qvp_word_bands_view(PG(h), (const uint32_t*)w, (uint32_t)n, (uint8_t)height, padX, padY, b, cap)
                                   : qvp_word_bands(PG(h), (const uint32_t*)w, (uint32_t)n, (uint8_t)height, padX, padY, b, cap));
    (*env)->ReleaseIntArrayElements(env, words, w, JNI_ABORT); jintArray a = boxes_out(env, b, k); COLLECT_END(b); return a;
}
jintArray FN(wordBands)(JNIEnv* env, jclass c, jlong h, jintArray words, jint height, jfloat padX, jfloat padY) { return word_bands(env, h, words, height, padX, padY, 0); }
jintArray FN(wordBandsView)(JNIEnv* env, jclass c, jlong h, jintArray words, jint height, jfloat padX, jfloat padY) { return word_bands(env, h, words, height, padX, padY, 1); }

/* ───────── selection ───────── */
void FN(select)(JNIEnv* env, jclass c, jlong h, jint anchor, jint focus) { qvp_select(PG(h), anchor < 0 ? QVP_NONE : (uint32_t)anchor, focus < 0 ? QVP_NONE : (uint32_t)focus); }
jintArray FN(selection)(JNIEnv* env, jclass c, jlong h) { uint32_t n = qvp_selection(PG(h), NULL, 0); uint32_t* b = (uint32_t*)malloc((n ? n : 1) * 4); qvp_selection(PG(h), b, n); jintArray a = ints(env, (const jint*)b, n); free(b); return a; }
jstring FN(selectionText)(JNIEnv* env, jclass c, jlong h, jboolean standard, jboolean signs, jboolean citation) { QvpStr s; qvp_selection_text(PG(h), standard ? 1 : 0, signs ? 1 : 0, citation ? 1 : 0, &s); return qstr(env, s); }

/* ───────── memorisation ───────── */
void FN(mask)(JNIEnv* env, jclass c, jlong h, jintArray t, jint mode) { TargetIn ti = target_in(env, t); qvp_mask(PG(h), &ti.t, (uint8_t)mode); target_done(env, &ti); }
void FN(maskFrom)(JNIEnv* env, jclass c, jlong h, jint word_index, jint mode) { qvp_mask_from(PG(h), (uint32_t)word_index, (uint8_t)mode); }
void FN(maskOptions)(JNIEnv* env, jclass c, jlong h, jint color, jfloat px, jfloat py, jfloat radius, jboolean reverse) { qvp_mask_options(PG(h), (uint32_t)color, px, py, radius, reverse ? 1 : 0); }
void FN(maskTransition)(JNIEnv* env, jclass c, jlong h, jint ms) { qvp_mask_transition(PG(h), (uint32_t)ms); }
jint FN(unmaskNext)(JNIEnv* env, jclass c, jlong h, jint n) { return (jint)qvp_unmask_next(PG(h), (uint32_t)n); }
jint FN(maskBack)(JNIEnv* env, jclass c, jlong h, jint n) { return (jint)qvp_mask_back(PG(h), (uint32_t)n); }
jboolean FN(unmaskWord)(JNIEnv* env, jclass c, jlong h, jint word_index) { return qvp_unmask_word(PG(h), (uint32_t)word_index) ? JNI_TRUE : JNI_FALSE; }
jboolean FN(maskWord)(JNIEnv* env, jclass c, jlong h, jint word_index) { return qvp_mask_word(PG(h), (uint32_t)word_index) ? JNI_TRUE : JNI_FALSE; }
void FN(unmaskAll)(JNIEnv* env, jclass c, jlong h) { qvp_unmask_all(PG(h)); }
void FN(maskAll)(JNIEnv* env, jclass c, jlong h) { qvp_mask_all(PG(h)); }
void FN(removeMask)(JNIEnv* env, jclass c, jlong h) { qvp_mask_remove(PG(h)); }
jintArray FN(maskHidden)(JNIEnv* env, jclass c, jlong h) { uint32_t n = qvp_mask_hidden(PG(h), NULL, 0); uint32_t* b = (uint32_t*)malloc((n ? n : 1) * 4); qvp_mask_hidden(PG(h), b, n); jintArray a = ints(env, (const jint*)b, n); free(b); return a; }
jintArray FN(maskWords)(JNIEnv* env, jclass c, jlong h) { uint32_t n = qvp_mask_words(PG(h), NULL, 0); uint32_t* b = (uint32_t*)malloc((n ? n : 1) * 4); qvp_mask_words(PG(h), b, n); jintArray a = ints(env, (const jint*)b, n); free(b); return a; }
jintArray FN(maskBoxesView)(JNIEnv* env, jclass c, jlong h) { uint32_t n = qvp_mask_boxes_view(PG(h), NULL, 0); QvpBox* b = (QvpBox*)malloc((n ? n : 1) * sizeof(QvpBox)); qvp_mask_boxes_view(PG(h), b, n); jintArray a = boxes_out(env, b, n); free(b); return a; }
jint FN(revealStart)(JNIEnv* env, jclass c, jlong h, jint lit, jboolean byAyah, jint grey, jint ink, jboolean ayahMarks, jint ms) { return (jint)qvp_reveal_start(PG(h), (uint32_t)lit, byAyah ? 1 : 0, (uint32_t)grey, (uint32_t)ink, ayahMarks ? 1 : 0, (uint32_t)ms); }
jboolean FN(revealGoto)(JNIEnv* env, jclass c, jlong h, jlong at) { return qvp_reveal_goto(PG(h), (int64_t)at) ? JNI_TRUE : JNI_FALSE; }
jlong FN(revealPosition)(JNIEnv* env, jclass c, jlong h) { return (jlong)qvp_reveal_position(PG(h)); }
jint FN(revealStepCount)(JNIEnv* env, jclass c, jlong h) { return (jint)qvp_reveal_step_count(PG(h)); }
jlong FN(revealStepOf)(JNIEnv* env, jclass c, jlong h, jint word_index) { return (jlong)qvp_reveal_step_of(PG(h), (uint32_t)word_index); }
void FN(revealStop)(JNIEnv* env, jclass c, jlong h) { qvp_reveal_stop(PG(h)); }

/* ───────── crop ───────── */
/* {x0, y0, x1, y1, nWords, ayahMarkDecoration(-1)} */
jfloatArray FN(cropBounds)(JNIEnv* env, jclass c, jlong h, jintArray t, jfloat pad, jboolean keep) {
    TargetIn ti = target_in(env, t); QvpCropBounds cb; int ok = qvp_crop_bounds(PG(h), &ti.t, pad, keep ? 1 : 0, &cb); target_done(env, &ti);
    if (!ok) return NULL; float v[6] = { cb.x0, cb.y0, cb.x1, cb.y1, (float)cb.n_words, cb.ayah_mark_decoration == QVP_NONE ? -1.f : (float)cb.ayah_mark_decoration }; return floats(env, v, 6);
}
jstring FN(cropSvg)(JNIEnv* env, jclass c, jlong h, jintArray t, jfloat pad, jboolean keep, jint bg) {
    TargetIn ti = target_in(env, t); QvpStr s; int ok = qvp_crop_svg(PG(h), &ti.t, pad, keep ? 1 : 0, (uint32_t)bg, &s); target_done(env, &ti);
    return ok ? qstr(env, s) : NULL;
}

/* ───────── atlas ───────── */
jlong FN(atlasLoad)(JNIEnv* env, jclass c, jbyteArray bytes) { jsize n = (*env)->GetArrayLength(env, bytes); jbyte* p = (*env)->GetByteArrayElements(env, bytes, NULL); QvpAtlas* a = qvp_atlas_load((const uint8_t*)p, (size_t)n); (*env)->ReleaseByteArrayElements(env, bytes, p, JNI_ABORT); return (jlong)(intptr_t)a; }
jstring FN(atlasJson)(JNIEnv* env, jclass c, jlong h) { QvpStr s; qvp_atlas_json(AT(h), &s); return qstr(env, s); }
void FN(atlasFree)(JNIEnv* env, jclass c, jlong h) { qvp_atlas_free(AT(h)); }
jint FN(atlasPageOf)(JNIEnv* env, jclass c, jlong h, jint s, jint a) { return qvp_atlas_page_of(AT(h), (uint32_t)s, (uint32_t)a); }
jintArray FN(atlasPageRange)(JNIEnv* env, jclass c, jlong h, jint page) { uint16_t o[4]; if (!qvp_atlas_page_range(AT(h), (uint32_t)page, o)) return NULL; jint v[4] = { o[0], o[1], o[2], o[3] }; return ints(env, v, 4); }
jint FN(atlasPageCount)(JNIEnv* env, jclass c, jlong h) { return (jint)qvp_atlas_page_count(AT(h)); }
jint FN(atlasSurahCount)(JNIEnv* env, jclass c, jlong h) { return (jint)qvp_atlas_surah_count(AT(h)); }
static jobjectArray atlas_surah_out(JNIEnv* env, QvpAtlasSurah* s) {
    /* Strings: n, firstPage, ayahCount, place, arabic, latin, english */
    jobjectArray arr = (*env)->NewObjectArray(env, 7, (*env)->FindClass(env, "java/lang/String"), NULL);
    char buf[16];
    snprintf(buf, sizeof buf, "%u", s->number); (*env)->SetObjectArrayElement(env, arr, 0, (*env)->NewStringUTF(env, buf));
    snprintf(buf, sizeof buf, "%u", s->first_page); (*env)->SetObjectArrayElement(env, arr, 1, (*env)->NewStringUTF(env, buf));
    snprintf(buf, sizeof buf, "%u", s->ayah_count); (*env)->SetObjectArrayElement(env, arr, 2, (*env)->NewStringUTF(env, buf));
    snprintf(buf, sizeof buf, "%u", s->place); (*env)->SetObjectArrayElement(env, arr, 3, (*env)->NewStringUTF(env, buf));
    (*env)->SetObjectArrayElement(env, arr, 4, qstr(env, s->arabic)); (*env)->SetObjectArrayElement(env, arr, 5, qstr(env, s->latin)); (*env)->SetObjectArrayElement(env, arr, 6, qstr(env, s->english));
    return arr;
}
jobjectArray FN(atlasSurah)(JNIEnv* env, jclass c, jlong h, jint n) { QvpAtlasSurah s; if (!qvp_atlas_surah(AT(h), (uint32_t)n, &s)) return NULL; return atlas_surah_out(env, &s); }
jobjectArray FN(atlasSurahAt)(JNIEnv* env, jclass c, jlong h, jint i) { QvpAtlasSurah s; if (!qvp_atlas_surah_at(AT(h), (uint32_t)i, &s)) return NULL; return atlas_surah_out(env, &s); }
jintArray FN(atlasDivision)(JNIEnv* env, jclass c, jlong h, jint division, jint n) { QvpAtlasRubuAlHizb r; if (!qvp_atlas_division(AT(h), (uint8_t)division, (uint32_t)n, &r)) return NULL; jint v[4] = { r.rubu_al_hizb, r.surah, r.ayah, r.page }; return ints(env, v, 4); }
jint FN(atlasDivisionOf)(JNIEnv* env, jclass c, jlong h, jint division, jint s, jint a) { return qvp_atlas_division_of(AT(h), (uint8_t)division, (uint32_t)s, (uint32_t)a); }
jintArray FN(atlasPagesOfJuz)(JNIEnv* env, jclass c, jlong h, jint n) { uint16_t o[2]; if (!qvp_atlas_pages_of_juz(AT(h), (uint32_t)n, o)) return NULL; jint v[2] = { o[0], o[1] }; return ints(env, v, 2); }
jintArray FN(atlasSearchSurahs)(JNIEnv* env, jclass c, jlong h, jstring text) {
    uint32_t n; uint8_t* b = jbytes(env, text, &n);
    COLLECT(uint16_t, 128, o, k, qvp_atlas_search_surahs(AT(h), b, n, o, cap)); free(b);
    jint* v = (jint*)malloc((k ? k : 1) * sizeof(jint)); for (uint32_t i = 0; i < k; i++) v[i] = o[i];
    jintArray a = ints(env, v, k); free(v); COLLECT_END(o); return a;
}

/* ───────── passage ───────── */
#define PS(h) ((QvpPassage*)(intptr_t)(h))
/* the page handles a LongArray carries, as the engine wants them (caller frees) */
static const QvpPage** page_handles(JNIEnv* env, jlongArray pages, uint32_t* n) {
    jsize k = (*env)->GetArrayLength(env, pages);
    const QvpPage** out = (const QvpPage**)malloc((k ? k : 1) * sizeof(QvpPage*));
    jlong* v = (*env)->GetLongArrayElements(env, pages, NULL);
    for (jsize i = 0; i < k; i++) out[i] = PG(v[i]);
    (*env)->ReleaseLongArrayElements(env, pages, v, JNI_ABORT);
    *n = (uint32_t)k; return out;
}
jlong FN(passageLoad)(JNIEnv* env, jclass c, jlongArray pages, jint surah, jint from, jint to) {
    uint32_t n; const QvpPage** p = page_handles(env, pages, &n);
    QvpPassage* ps = qvp_passage_load(p, n, (uint32_t)surah, (uint32_t)from, (uint32_t)to);
    free(p); return (jlong)(intptr_t)ps;
}
jlong FN(passageLoadBasmalah)(JNIEnv* env, jclass c, jlongArray pages, jint surah) {
    uint32_t n; const QvpPage** p = page_handles(env, pages, &n);
    QvpPassage* ps = qvp_passage_load_basmalah(p, n, (uint32_t)surah);
    free(p); return (jlong)(intptr_t)ps;
}
jlong FN(passageLoadAyahMark)(JNIEnv* env, jclass c, jlongArray pages, jint surah, jint ayah) {
    uint32_t n; const QvpPage** p = page_handles(env, pages, &n);
    QvpPassage* ps = qvp_passage_load_ayah_mark(p, n, (uint32_t)surah, (uint32_t)ayah);
    free(p); return (jlong)(intptr_t)ps;
}
void FN(passageFree)(JNIEnv* env, jclass c, jlong h) { qvp_passage_free(PS(h)); }
jint FN(passageAyahCount)(JNIEnv* env, jclass c, jlong h) { return (jint)qvp_passage_ayah_count(PS(h)); }
jstring FN(passageAyahText)(JNIEnv* env, jclass c, jlong h, jint i) { QvpStr s; qvp_passage_ayah_text(PS(h), (uint32_t)i, &s); return qstr(env, s); }
jfloat FN(passageLineSpacing)(JNIEnv* env, jclass c, jlong h) { return qvp_passage_line_spacing(PS(h)); }
/* spec {width, scale, lineSpacing, padding, align, keepAyahMark, maxRows, ellipsisWidth, maxStretch, omitAyahMarks} →
   {width, height, scale, lineSpacing, nRows, nWords, nAyahs, nDraws, isTruncated, ellipsisX0, ellipsisY0,
   ellipsisX1, ellipsisY1}; null when the spec is out of range */
jfloatArray FN(passageLayout)(JNIEnv* env, jclass c, jlong h, jfloatArray spec) {
    jfloat f[10]; (*env)->GetFloatArrayRegion(env, spec, 0, 10, f);
    QvpPassageSpec s = { sizeof s, f[0], f[1], f[2], f[3], (uint8_t)f[4], f[5] > 0.5f ? 1u : 0u, f[9] > 0.5f ? 1u : 0u, { 0 },
                         (uint32_t)f[6], f[7], f[8] };
    QvpPassageLayout l;
    if (!qvp_passage_layout(PS(h), &s, &l)) return NULL;
    float v[13] = { l.width, l.height, l.scale, l.line_spacing, (float)l.n_rows, (float)l.n_words, (float)l.n_ayahs, (float)l.n_draws,
                    (float)l.is_truncated, l.ellipsis_x0, l.ellipsis_y0, l.ellipsis_x1, l.ellipsis_y1 };
    return floats(env, v, 13);
}
/* 5 per row: x0, y0, x1, y1, baseline */
jfloatArray FN(passageRows)(JNIEnv* env, jclass c, jlong h) {
    uint32_t n = qvp_passage_rows(PS(h), NULL, 0);
    if (!n) return floats(env, NULL, 0);
    QvpPassageRow* r = (QvpPassageRow*)malloc(n * sizeof(QvpPassageRow));
    qvp_passage_rows(PS(h), r, n);
    float* v = (float*)malloc(n * 5 * sizeof(float));
    for (uint32_t i = 0; i < n; i++) { float* o = v + i * 5; o[0] = r[i].x0; o[1] = r[i].y0; o[2] = r[i].x1; o[3] = r[i].y1; o[4] = r[i].baseline; }
    jfloatArray a = floats(env, v, (jsize)(n * 5)); free(v); free(r); return a;
}
/* 13 per word: surah, ayah, word, page, row, x0, y0, x1, y1 (the word and its signs),
   word_x0, word_y0, word_x1, word_y1 (the word alone) */
jfloatArray FN(passageWords)(JNIEnv* env, jclass c, jlong h) {
    uint32_t n = qvp_passage_words(PS(h), NULL, 0);
    if (!n) return floats(env, NULL, 0);
    QvpPassageWord* w = (QvpPassageWord*)malloc(n * sizeof(QvpPassageWord));
    qvp_passage_words(PS(h), w, n);
    float* v = (float*)malloc(n * 13 * sizeof(float));
    for (uint32_t i = 0; i < n; i++) {
        float* o = v + i * 13;
        o[0] = w[i].surah; o[1] = w[i].ayah; o[2] = w[i].word; o[3] = w[i].page; o[4] = (float)w[i].row;
        o[5] = w[i].x0; o[6] = w[i].y0; o[7] = w[i].x1; o[8] = w[i].y1;
        o[9] = w[i].word_x0; o[10] = w[i].word_y0; o[11] = w[i].word_x1; o[12] = w[i].word_y1;
    }
    jfloatArray a = floats(env, v, (jsize)(n * 13)); free(v); free(w); return a;
}
/* 6 per ayah: surah, ayah, x0, y0, x1, y1 */
jfloatArray FN(passageAyahs)(JNIEnv* env, jclass c, jlong h) {
    uint32_t n = qvp_passage_ayahs(PS(h), NULL, 0);
    if (!n) return floats(env, NULL, 0);
    QvpPassageAyah* y = (QvpPassageAyah*)malloc(n * sizeof(QvpPassageAyah));
    qvp_passage_ayahs(PS(h), y, n);
    float* v = (float*)malloc(n * 6 * sizeof(float));
    for (uint32_t i = 0; i < n; i++) { float* o = v + i * 6; o[0] = y[i].surah; o[1] = y[i].ayah; o[2] = y[i].x0; o[3] = y[i].y0; o[4] = y[i].x1; o[5] = y[i].y1; }
    jfloatArray a = floats(env, v, (jsize)(n * 6)); free(v); free(y); return a;
}
/* {page, path, placement} triples, in drawing order */
jintArray FN(passageDrawList)(JNIEnv* env, jclass c, jlong h) {
    uint32_t n = qvp_passage_draw_list(PS(h), NULL, 0);
    if (!n) return ints(env, NULL, 0);
    uint32_t* v = (uint32_t*)malloc(n * 3 * sizeof(uint32_t));
    qvp_passage_draw_list(PS(h), v, n);
    jintArray a = ints(env, (const jint*)v, (jsize)(n * 3)); free(v); return a;
}
/* the draw list as the pages style it now: {page, path, placement} triples, a cut path whose pieces differ in colour
   listed as its pieces */
jintArray FN(passageStyledDrawList)(JNIEnv* env, jclass c, jlong h, jlongArray pages) {
    uint32_t k; const QvpPage** p = page_handles(env, pages, &k);
    uint32_t n = qvp_passage_styled_draw_list(PS(h), p, k, NULL, 0);
    if (!n) { free(p); return ints(env, NULL, 0); }
    uint32_t* v = (uint32_t*)malloc(n * 3 * sizeof(uint32_t));
    n = qvp_passage_styled_draw_list(PS(h), p, k, v, n);
    jintArray a = ints(env, (const jint*)v, (jsize)(n * 3)); free(v); free(p); return a;
}
/* what a passage draw list's placement indexes: {dx, dy, kx, ky} each */
jfloatArray FN(passagePlacements)(JNIEnv* env, jclass c, jlong h) {
    uint32_t n = qvp_passage_placements(PS(h), NULL, 0);
    if (!n) return floats(env, NULL, 0);
    float* v = (float*)malloc(n * 4 * sizeof(float));
    qvp_passage_placements(PS(h), v, n);
    jfloatArray a = floats(env, v, (jsize)(n * 4)); free(v); return a;
}

/* ───────── dress: another mushaf's ornaments ───────── */
#define OR(h) ((const QvpOrnaments*)(intptr_t)(h))
static jbyteArray bytes_out(JNIEnv* env, const uint8_t* v, uint32_t n) { jbyteArray a = (*env)->NewByteArray(env, (jsize)n); if (n) (*env)->SetByteArrayRegion(env, a, 0, (jsize)n, (const jbyte*)v); return a; }
jlong FN(ornamentsLoad)(JNIEnv* env, jclass c, jbyteArray bytes) {
    jsize n = (*env)->GetArrayLength(env, bytes); jbyte* p = (*env)->GetByteArrayElements(env, bytes, NULL);
    QvpOrnaments* s = qvp_ornaments_load((const uint8_t*)p, (size_t)n);
    (*env)->ReleaseByteArrayElements(env, bytes, p, JNI_ABORT);
    return (jlong)(intptr_t)s;
}
jint FN(ornamentsAdd)(JNIEnv* env, jclass c, jlong h, jbyteArray bytes) {
    jsize n = (*env)->GetArrayLength(env, bytes); jbyte* p = (*env)->GetByteArrayElements(env, bytes, NULL);
    jint r = (jint)qvp_ornaments_add((QvpOrnaments*)(intptr_t)h, (const uint8_t*)p, (size_t)n);
    (*env)->ReleaseByteArrayElements(env, bytes, p, JNI_ABORT);
    return r;
}
void FN(ornamentsFree)(JNIEnv* env, jclass c, jlong h) { qvp_ornaments_free((QvpOrnaments*)(intptr_t)h); }
jint FN(ornamentCount)(JNIEnv* env, jclass c, jlong h) { return (jint)qvp_ornament_count(OR(h)); }
/* QvpOrnament's numbers {kind, lineage, nParts, hasPlaques, redistributable}; null when there is no such ornament */
jintArray FN(ornamentInfo)(JNIEnv* env, jclass c, jlong h, jint i) {
    QvpOrnament o = {0}; if (!qvp_ornament_info(OR(h), (uint32_t)i, &o)) return NULL;
    jint v[5] = { (jint)o.kind, (jint)o.lineage, (jint)o.n_parts, (jint)o.has_plaques, (jint)o.redistributable };
    return ints(env, v, 5);
}
/* QvpOrnament's strings {style, riwayah, licenseId, licenseStatus, attribution} */
jobjectArray FN(ornamentStrings)(JNIEnv* env, jclass c, jlong h, jint i) {
    QvpOrnament o = {0}; if (!qvp_ornament_info(OR(h), (uint32_t)i, &o)) return NULL;
    jclass sc = (*env)->FindClass(env, "java/lang/String");
    jobjectArray arr = (*env)->NewObjectArray(env, 5, sc, NULL);
    (*env)->DeleteLocalRef(env, sc);
    (*env)->SetObjectArrayElement(env, arr, 0, qstr(env, o.style)); (*env)->SetObjectArrayElement(env, arr, 1, qstr(env, o.riwayah));
    (*env)->SetObjectArrayElement(env, arr, 2, qstr(env, o.license_id)); (*env)->SetObjectArrayElement(env, arr, 3, qstr(env, o.license_status));
    (*env)->SetObjectArrayElement(env, arr, 4, qstr(env, o.attribution));
    return arr;
}
jint FN(ornamentFind)(JNIEnv* env, jclass c, jlong h, jint kind, jstring style) {
    uint32_t n; uint8_t* b = jbytes(env, style, &n);
    jint r = (jint)qvp_ornament_find(OR(h), (uint32_t)kind, b, n); free(b); return r;
}
/* QvpOrnamentPart's numbers {colour, stroke}; null when there is no such part */
jintArray FN(ornamentPart)(JNIEnv* env, jclass c, jlong h, jint i, jint part) {
    QvpOrnamentPart p = {0}; if (!qvp_ornament_part(OR(h), (uint32_t)i, (uint32_t)part, &p)) return NULL;
    jint v[2] = { (jint)p.color, (jint)p.stroke }; return ints(env, v, 2);
}
jstring FN(ornamentPartName)(JNIEnv* env, jclass c, jlong h, jint i, jint part) {
    QvpOrnamentPart p = {0}; if (!qvp_ornament_part(OR(h), (uint32_t)i, (uint32_t)part, &p)) return NULL;
    return qstr(env, p.name);
}
/* QvpDressSpec: choices are the ints {ayahMark, surahHeader, pageFrame, marginFrame, lettering (-1 for QVP_NONE), labels,
   lineArt, dark, atBinding}, sizes the floats {gap, bandGap, ayahMarkScale, pageFrameScale, labelScale, gapY}, and colours (ornament, part, rgba)
   triples, or null for the designs' own. The colours stay pinned in *col until the caller releases them. */
static QvpDressSpec dress_spec(JNIEnv* env, jintArray choices, jfloatArray sizes, jintArray colors, jint** col) {
    jint i[9]; (*env)->GetIntArrayRegion(env, choices, 0, 9, i);
    jfloat f[6]; (*env)->GetFloatArrayRegion(env, sizes, 0, 6, f);
    jsize n = colors ? (*env)->GetArrayLength(env, colors) : 0;
    *col = n ? (*env)->GetIntArrayElements(env, colors, NULL) : NULL;
    QvpDressSpec s;
    memset(&s, 0, sizeof s);
    s.struct_size = sizeof s;
    s.ayah_mark = (uint32_t)i[0]; s.surah_header = (uint32_t)i[1]; s.page_frame = (uint32_t)i[2]; s.margin_frame = (uint32_t)i[3];
    s.lettering = (uint32_t)i[4]; s.labels = (uint32_t)i[5]; s.line_art = (uint32_t)i[6]; s.dark = i[7] ? 1u : 0u;
    s.at_binding = i[8] ? 1u : 0u;
    s.gap = f[0]; s.band_gap = f[1]; s.ayah_mark_scale = f[2]; s.page_frame_scale = f[3]; s.label_scale = f[4]; s.gap_y = f[5];
    s.colors = (const uint32_t*)*col; s.n_colors = (uint32_t)(n / 3);
    return s;
}
jboolean FN(dress)(JNIEnv* env, jclass c, jlong h, jlong set, jintArray choices, jfloatArray sizes, jintArray colors) {
    jint* col;
    QvpDressSpec s = dress_spec(env, choices, sizes, colors, &col);
    int r = qvp_dress(PG(h), OR(set), &s);
    if (col) (*env)->ReleaseIntArrayElements(env, colors, col, JNI_ABORT);
    return r ? JNI_TRUE : JNI_FALSE;
}
void FN(undress)(JNIEnv* env, jclass c, jlong h) { qvp_undress(PG(h)); }
/* QvpDressInfo: {ayahMark, surahHeader, pageFrame, marginFrame, lettering (-1 for none), nAyahMarks, nSurahHeaders,
   nFrameRepeats, nLabels, nDraws, revision}, then viewBox[4] as float bits; null when not dressed */
jintArray FN(dressInfo)(JNIEnv* env, jclass c, jlong h) {
    QvpDressInfo d = {0}; if (!qvp_dress_info(PG(h), &d)) return NULL;
    jint v[15] = { (jint)d.ayah_mark, (jint)d.surah_header, (jint)d.page_frame, (jint)d.margin_frame, (jint)d.lettering, (jint)d.n_ayah_marks,
                   (jint)d.n_surah_headers, (jint)d.n_frame_repeats, (jint)d.n_labels, (jint)d.n_draws, (jint)d.revision };
    for (int k = 0; k < 4; k++) v[11 + k] = ibits(d.view_box[k]);
    return ints(env, v, 15);
}
/* The ornament display list. The draws are QvpOrnamentDraw as it lies in memory, 14 ints each: {outline, colour, flags,
   strokeWidth (float bits), part, placement (-1 for the border and the labels), firstStop, nStops, transform[6] (float
   bits)}. The stops are 2 ints each: {offset (float bits), colour}. */
_Static_assert(sizeof(QvpOrnamentDraw) == 14 * sizeof(jint), "QvpOrnamentDraw is 14 ints");
_Static_assert(sizeof(QvpGradientStop) == 2 * sizeof(jint), "QvpGradientStop is 2 ints");
static jintArray draws_out(JNIEnv* env, const QvpDressDraws* d) { return ints(env, (const jint*)d->draws, (jsize)(d->n_draws * 14)); }
static jintArray stops_out(JNIEnv* env, const QvpDressDraws* d) { return ints(env, (const jint*)d->stops, (jsize)(d->n_stops * 2)); }
jintArray FN(dressDraws)(JNIEnv* env, jclass c, jlong h) { QvpDressDraws d = {0}; qvp_dress_draw_list(PG(h), &d); return draws_out(env, &d); }
jintArray FN(dressStops)(JNIEnv* env, jclass c, jlong h) { QvpDressDraws d = {0}; qvp_dress_draw_list(PG(h), &d); return stops_out(env, &d); }
/* the path of one outline, its ops and its points as the page geometry has them; empty when no draw names it */
jbyteArray FN(dressOutlineOps)(JNIEnv* env, jclass c, jlong h, jint number) { QvpOutline o = {0}; qvp_dress_outline(PG(h), (uint32_t)number, &o); return bytes_out(env, o.ops, o.ops_len); }
jfloatArray FN(dressOutlinePts)(JNIEnv* env, jclass c, jlong h, jint number) { QvpOutline o = {0}; qvp_dress_outline(PG(h), (uint32_t)number, &o); return floats(env, o.pts, (jsize)o.pts_len); }
/* 13 per label: label, side, isDrawn, number, x0, y0, x1, y1, inkX0, inkY0, inkX1, inkY1, baseline */
jfloatArray FN(dressLabels)(JNIEnv* env, jclass c, jlong h) {
    uint32_t n = qvp_dress_labels(PG(h), NULL, 0);
    if (!n) return floats(env, NULL, 0);
    QvpPageLabel* l = (QvpPageLabel*)malloc(n * sizeof(QvpPageLabel));
    qvp_dress_labels(PG(h), l, n);
    float* v = (float*)malloc(n * 13 * sizeof(float));
    for (uint32_t i = 0; i < n; i++) {
        float* o = v + i * 13;
        o[0] = l[i].label; o[1] = l[i].side; o[2] = l[i].is_drawn; o[3] = (float)l[i].number;
        o[4] = l[i].x0; o[5] = l[i].y0; o[6] = l[i].x1; o[7] = l[i].y1;
        o[8] = l[i].ink_x0; o[9] = l[i].ink_y0; o[10] = l[i].ink_x1; o[11] = l[i].ink_y1; o[12] = l[i].baseline;
    }
    jfloatArray a = floats(env, v, (jsize)(n * 13)); free(v); free(l); return a;
}
/* a passage in another mushaf's medallion: the spec a page takes, of which only the medallion counts. The draws, the
   stops and the outlines come as a page's do; each placement indexes passagePlacements */
jboolean FN(passageDress)(JNIEnv* env, jclass c, jlong h, jlong set, jintArray choices, jfloatArray sizes, jintArray colors) {
    jint* col;
    QvpDressSpec s = dress_spec(env, choices, sizes, colors, &col);
    int r = qvp_passage_dress(PS(h), OR(set), &s);
    if (col) (*env)->ReleaseIntArrayElements(env, colors, col, JNI_ABORT);
    return r ? JNI_TRUE : JNI_FALSE;
}
void FN(passageUndress)(JNIEnv* env, jclass c, jlong h) { qvp_passage_undress(PS(h)); }
jintArray FN(passageDressDraws)(JNIEnv* env, jclass c, jlong h) { QvpDressDraws d = {0}; qvp_passage_dress_draw_list(PS(h), &d); return draws_out(env, &d); }
jintArray FN(passageDressStops)(JNIEnv* env, jclass c, jlong h) { QvpDressDraws d = {0}; qvp_passage_dress_draw_list(PS(h), &d); return stops_out(env, &d); }
jbyteArray FN(passageDressOutlineOps)(JNIEnv* env, jclass c, jlong h, jint number) { QvpOutline o = {0}; qvp_passage_dress_outline(PS(h), (uint32_t)number, &o); return bytes_out(env, o.ops, o.ops_len); }
jfloatArray FN(passageDressOutlinePts)(JNIEnv* env, jclass c, jlong h, jint number) { QvpOutline o = {0}; qvp_passage_dress_outline(PS(h), (uint32_t)number, &o); return floats(env, o.pts, (jsize)o.pts_len); }

/* ───────── tajweed: a printed mushaf's colour scheme ───────── */
/* A scheme is its own handle. A class index of -1 is QVP_NONE, which takes every class; the class under
   a character comes back as -1 when there is none. Colours stay 0xRRGGBBAA. */
#define TJ(h) ((const QvpTajweed*)(intptr_t)(h))
jlong FN(tajweedLoad)(JNIEnv* env, jclass c, jbyteArray bytes) {
    jsize n = (*env)->GetArrayLength(env, bytes); jbyte* p = (*env)->GetByteArrayElements(env, bytes, NULL);
    QvpTajweed* t = qvp_tajweed_load((const uint8_t*)p, (size_t)n);
    (*env)->ReleaseByteArrayElements(env, bytes, p, JNI_ABORT);
    return (jlong)(intptr_t)t;
}
void FN(tajweedFree)(JNIEnv* env, jclass c, jlong h) { qvp_tajweed_free((QvpTajweed*)(intptr_t)h); }
jstring FN(tajweedHeader)(JNIEnv* env, jclass c, jlong h) { QvpStr s = {0}; qvp_tajweed_header(TJ(h), &s); return qstr(env, s); }
jint FN(tajweedClassCount)(JNIEnv* env, jclass c, jlong h) { return (jint)qvp_tajweed_class_count(TJ(h)); }
jint FN(tajweedClassColor)(JNIEnv* env, jclass c, jlong h, jint i) { return (jint)qvp_tajweed_class_color(TJ(h), (uint32_t)i); }
jint FN(tajweedClassAt)(JNIEnv* env, jclass c, jlong h, jlong t, jint w, jint at) {
    uint32_t k = qvp_tajweed_class_at(PG(h), TJ(t), (uint32_t)w, (uint32_t)at);
    return k == QVP_NONE ? -1 : (jint)k;
}
jint FN(styleAddTajweed)(JNIEnv* env, jclass c, jlong h, jint layer, jlong t, jint classIndex, jint rgba, jint ms) {
    return (jint)qvp_style_add_tajweed(PG(h), layer, TJ(t), (uint32_t)classIndex, (uint32_t)rgba, (uint32_t)ms);
}

/* ───────── names ───────── */
jstring FN(markName)(JNIEnv* env, jclass c, jint m) { QvpStr s; qvp_mark_name((uint8_t)m, &s); return qstr(env, s); }
jstring FN(familyName)(JNIEnv* env, jclass c, jint f) { QvpStr s; qvp_family_name((uint8_t)f, &s); return qstr(env, s); }
jstring FN(kindName)(JNIEnv* env, jclass c, jint k) { QvpStr s; qvp_kind_name((uint8_t)k, &s); return qstr(env, s); }
jstring FN(categoryName)(JNIEnv* env, jclass c, jint k) { QvpStr s; qvp_category_name((uint8_t)k, &s); return qstr(env, s); }
jint FN(markFromName)(JNIEnv* env, jclass c, jstring name) { uint32_t n; uint8_t* b = jbytes(env, name, &n); jint r = qvp_mark_from_name(b, n); free(b); return r; }
jint FN(markCategory)(JNIEnv* env, jclass c, jint m) { return qvp_mark_category((uint8_t)m); }
jint FN(nameCount)(JNIEnv* env, jclass c, jint table) { return (jint)qvp_name_count((uint8_t)table); }
jstring FN(name)(JNIEnv* env, jclass c, jint table, jint id) { QvpStr s; qvp_name((uint8_t)table, (uint8_t)id, &s); return qstr(env, s); }
jint FN(nameId)(JNIEnv* env, jclass c, jint table, jstring name) { uint32_t n; uint8_t* b = jbytes(env, name, &n); jint r = qvp_name_id((uint8_t)table, b, n); free(b); return r; }
/* (states alpha << 32) | rgba, or -1 for a string that is no colour */
jlong FN(colorParse)(JNIEnv* env, jclass c, jstring text) { uint32_t n, rgba = 0; uint8_t* b = jbytes(env, text, &n); int r = qvp_color_parse(b, n, &rgba); free(b); return r ? (((jlong)(r == 1) << 32) | rgba) : -1; }
/* {found, target, a, b, c}, or NULL for a string that is no target */
jintArray FN(targetParse)(JNIEnv* env, jclass c, jstring text) { uint32_t n; QvpTarget t; uint8_t* b = jbytes(env, text, &n); int r = qvp_target_parse(b, n, &t); free(b); if (!r) return NULL; jint v[5] = { r, t.target, (jint)t.a, (jint)t.b, (jint)t.c }; return ints(env, v, 5); }
jstring FN(version)(JNIEnv* env, jclass c) { QvpStr s; qvp_version(&s); return qstr(env, s); }
jint FN(formatVersion)(JNIEnv* env, jclass c) { return (jint)qvp_format_version(); }
jstring FN(engineName)(JNIEnv* env, jclass c) { return (*env)->NewStringUTF(env, qvp_engine_name()); }

/* ── 11b: what the views and wrappers took from the core ── */
jstring FN(lastError)(JNIEnv* env, jclass c) { QvpStr s = {0}; qvp_last_error(&s); return qstr(env, s); }
jstring FN(pageLabel)(JNIEnv* env, jclass c, jlong h, jint language) { QvpStr s = {0}; qvp_page_label(PG(h), (uint8_t)language, &s); return qstr(env, s); }
jstring FN(pageLabelWithAtlas)(JNIEnv* env, jclass c, jlong h, jlong atlas, jint language) { QvpStr s = {0}; qvp_page_label_with_atlas(PG(h), AT(atlas), (uint8_t)language, &s); return qstr(env, s); }
jboolean FN(selectionBand)(JNIEnv* env, jclass c, jlong h, jintArray si, jfloatArray sf) {
    if (!si) return qvp_selection_band(PG(h), NULL) ? JNI_TRUE : JNI_FALSE;
    QvpHighlightStyle s = hl_in(env, si, sf); return qvp_selection_band(PG(h), &s) ? JNI_TRUE : JNI_FALSE;
}
jfloatArray FN(decorationPlacement)(JNIEnv* env, jclass c, jlong h, jint i) {
    float v[4]; if (!qvp_decoration_placement(PG(h), (uint32_t)i, v)) return NULL;
    jfloatArray a = (*env)->NewFloatArray(env, 4); (*env)->SetFloatArrayRegion(env, a, 0, 4, v); return a;
}
static jobjectArray strings(JNIEnv* env, uint32_t n) {
    jclass sc = (*env)->FindClass(env, "java/lang/String");
    jobjectArray a = (*env)->NewObjectArray(env, (jsize)n, sc, NULL); (*env)->DeleteLocalRef(env, sc); return a;
}
static void put(JNIEnv* env, jobjectArray a, uint32_t k, QvpStr s) {
    jstring j = qstr(env, s); (*env)->SetObjectArrayElement(env, a, (jsize)k, j); (*env)->DeleteLocalRef(env, j);
}
jint FN(ornamentStyleCount)(JNIEnv* env, jclass c, jlong h) { return (jint)qvp_ornament_style_count(OR(h)); }
/* {lineage, ayah mark, surah header, page frame, margin frame}; -1 for a kind the style lacks */
jintArray FN(ornamentStyle)(JNIEnv* env, jclass c, jlong h, jint i) {
    QvpOrnamentStyle s = {0}; if (!qvp_ornament_style(OR(h), (uint32_t)i, &s)) return NULL;
    jint v[5] = { (jint)s.lineage, (jint)s.ayah_mark, (jint)s.surah_header, (jint)s.page_frame, (jint)s.margin_frame }; return ints(env, v, 5);
}
/* {style, riwayah} */
jobjectArray FN(ornamentStyleStrings)(JNIEnv* env, jclass c, jlong h, jint i) {
    QvpOrnamentStyle s = {0}; if (!qvp_ornament_style(OR(h), (uint32_t)i, &s)) return NULL;
    jobjectArray a = strings(env, 2); put(env, a, 0, s.style); put(env, a, 1, s.riwayah); return a;
}
/* {scheme, riwayah} */
jobjectArray FN(tajweedInfoStrings)(JNIEnv* env, jclass c, jlong h) {
    QvpTajweedInfo t = {0}; qvp_tajweed_info(TJ(h), &t);
    jobjectArray a = strings(env, 2); put(env, a, 0, t.scheme); put(env, a, 1, t.riwayah); return a;
}
jint FN(tajweedLegendCount)(JNIEnv* env, jclass c, jlong h) { QvpTajweedInfo t = {0}; qvp_tajweed_info(TJ(h), &t); return (jint)t.n_legend; }
jstring FN(tajweedClassId)(JNIEnv* env, jclass c, jlong h, jint i) { QvpTajweedClass k = {0}; qvp_tajweed_class(TJ(h), (uint32_t)i, &k); return qstr(env, k.id); }
jint FN(tajweedClassPriority)(JNIEnv* env, jclass c, jlong h, jint i) { QvpTajweedClass k = {0}; qvp_tajweed_class(TJ(h), (uint32_t)i, &k); return (jint)k.priority; }
/* {colour, class, class, ...} */
jintArray FN(tajweedLegend)(JNIEnv* env, jclass c, jlong h, jint i) {
    QvpTajweedLegend e = {0}; if (!qvp_tajweed_legend(TJ(h), (uint32_t)i, &e)) return NULL;
    jint* v = (jint*)malloc((e.n_classes + 1) * sizeof(jint)); v[0] = (jint)e.color;
    qvp_tajweed_legend_classes(TJ(h), (uint32_t)i, (uint32_t*)(v + 1), e.n_classes);
    jintArray a = ints(env, v, e.n_classes + 1); free(v); return a;
}
/* {language, text, language, text, ...} of one text of a scheme, QVP_TAJWEED_* */
jobjectArray FN(tajweedTexts)(JNIEnv* env, jclass c, jlong h, jint of, jint i) {
    QvpStr language = {0}, text = {0};
    uint32_t n = qvp_tajweed_text(TJ(h), (uint8_t)of, (uint32_t)i, 0, &language, &text);
    jobjectArray a = strings(env, n * 2);
    for (uint32_t k = 0; k < n; k++) { qvp_tajweed_text(TJ(h), (uint8_t)of, (uint32_t)i, k, &language, &text); put(env, a, k * 2, language); put(env, a, k * 2 + 1, text); }
    return a;
}
