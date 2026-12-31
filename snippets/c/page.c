/* The C samples. scripts/check.sh compiles this file, links it to the engine and runs it on a
 * page. */
// snippet:page
#include <stdio.h>
#include <stdlib.h>
#include "qvp.h"

int main(int argc, char **argv) {
    FILE *file = argc > 1 ? fopen(argv[1], "rb") : NULL;    /* such as 042.qvp */
    if (!file) { fputs("cannot open the page file\n", stderr); return 1; }
    static uint8_t bytes[4 << 20];
    size_t len = fread(bytes, 1, sizeof bytes, file);
    fclose(file);

    QvpPage *page = qvp_page_load(bytes, len);
    if (!page) {
        QvpStr error;
        qvp_last_error(&error);
        fprintf(stderr, "%.*s\n", (int)error.len, (const char *)error.ptr);
        return 1;
    }
    QvpPageInfo info;
    qvp_page_info(page, &info);
    QvpGeometry geometry;    /* the outlines your renderer draws */
    qvp_geometry(page, &geometry);
    printf("page %u: %u lines, %u words, %u paths\n", info.page, info.n_lines, info.n_words, info.n_paths);
    qvp_page_free(page);
    return 0;
}
// end
