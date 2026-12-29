/* Test-only PAM boundary. No real credentials or host PAM configuration.
 * Only callable after the harness replaces /etc, /run, /var/log and /tmp
 * in a non-initial user/mount/PID namespace. Do not install this binary. */
#define _GNU_SOURCE
#include <security/pam_appl.h>
#include <linux/magic.h>
#include <sys/vfs.h>
#include <unistd.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int is_tmpfs(const char *path) {
    struct statfs info;
    return statfs(path, &info) == 0 && (unsigned long)info.f_type == TMPFS_MAGIC;
}
static int private_fixture(void) {
    if (getuid() != 0 || geteuid() != 0 || !is_tmpfs("/etc") ||
        !is_tmpfs("/tmp") || !is_tmpfs("/run") || !is_tmpfs("/var/log"))
        return 0;
    FILE *mapping = fopen("/proc/self/uid_map", "r");
    if (!mapping) return 0;
    unsigned long inside, outside, count;
    int ok = fscanf(mapping, "%lu %lu %lu", &inside, &outside, &count) == 3 &&
        inside == 0 && outside != 0 && count == 1;
    unsigned long extra;
    if (fscanf(mapping, "%lu", &extra) != EOF) ok = 0;
    fclose(mapping);
    if (!ok) return 0;
    FILE *marker = fopen("/etc/bd-lock-fixture-only", "r");
    if (!marker) return 0;
    char value[64] = {0};
    ok = fgets(value, sizeof value, marker) != NULL &&
        strcmp(value, "BD_LOCK_SYNTHETIC_ONLY\n") == 0;
    fclose(marker);
    return ok;
}

struct state { const char *answer; int prompts; };
static int conversation(int count, const struct pam_message **messages,
                        struct pam_response **response, void *data) {
    struct state *state = data;
    if (count <= 0 || count > 8 || !messages || !response || !state)
        return PAM_CONV_ERR;
    struct pam_response *answers = calloc((size_t)count, sizeof *answers);
    if (!answers) return PAM_BUF_ERR;
    for (int i = 0; i < count; ++i) {
        if (!messages[i] || state->prompts++ >= 8) goto failed;
        switch (messages[i]->msg_style) {
        case PAM_PROMPT_ECHO_OFF:
            if (!state->answer) goto failed;
            answers[i].resp = strdup(state->answer);
            if (!answers[i].resp) goto failed;
            break;
        case PAM_TEXT_INFO:
        case PAM_ERROR_MSG:
            break; /* informational fixture messages deliberately not logged */
        default:
            goto failed; /* never supply a username/visible answer implicitly */
        }
    }
    *response = answers;
    return PAM_SUCCESS;
failed:
    for (int i = 0; i < count; ++i) {
        if (answers[i].resp) {
            explicit_bzero(answers[i].resp, strlen(answers[i].resp));
            free(answers[i].resp);
        }
    }
    free(answers);
    return PAM_CONV_ERR;
}

int main(int argc, char **argv) {
    if (!private_fixture()) {
        fputs("refused: isolated synthetic PAM fixture required\n", stderr);
        return 2;
    }
    const char *answer = NULL, *user = "bd-fixture";
    int expected = 0;
    if (argc != 2) return 2;
    if (!strcmp(argv[1], "correct")) {
        answer = "BD-fixture-only-password-2026";
        expected = 1;
    } else if (!strcmp(argv[1], "wrong")) {
        answer = "BD-fixture-only-incorrect";
    } else if (!strcmp(argv[1], "cancel")) {
        answer = NULL;
    } else if (!strcmp(argv[1], "unknown")) {
        user = "bd-nonexistent";
        answer = "BD-fixture-only-password-2026";
    } else return 2;
    struct state state = { .answer = answer, .prompts = 0 };
    struct pam_conv conv = { .conv = conversation, .appdata_ptr = &state };
    pam_handle_t *pam = NULL;
    int result = pam_start_confdir("bd-lock-fixture", user, &conv,
                                   "/etc/bd-lock-fixture-pam", &pam);
    if (result != PAM_SUCCESS) {
        fputs("synthetic PAM initialization failed\n", stderr);
        return 1;
    }
    result = pam_authenticate(pam, PAM_DISALLOW_NULL_AUTHTOK);
    if (result == PAM_SUCCESS)
        result = pam_acct_mgmt(pam, PAM_DISALLOW_NULL_AUTHTOK);
    int end = pam_end(pam, result);
    int accepted = result == PAM_SUCCESS && end == PAM_SUCCESS && state.prompts > 0;
    if (accepted != expected || end != PAM_SUCCESS) {
        fputs("unexpected synthetic PAM outcome\n", stderr);
        return 1;
    }
    printf("PASS synthetic PAM %s: %s\n", argv[1],
           accepted ? "verified password + account" : "denied");
    return 0;
}
