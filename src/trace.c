// Apple's signpost macros require compile-time C format strings.
#include <os/signpost.h>
void trace_event(int event) {
    static os_log_t log;
    static os_signpost_id_t navigation;
    if (!log) log = os_log_create("app.ytzoom.macos", OS_LOG_CATEGORY_POINTS_OF_INTEREST);
    if (event <= 1 && navigation) {
        os_signpost_interval_end(log, navigation, "Navigation");
        navigation = 0;
    }
    if (event == 1) {
        navigation = os_signpost_id_generate(log);
        os_signpost_interval_begin(log, navigation, "Navigation");
    } else if (event == 2) {
        os_signpost_event_emit(log, OS_SIGNPOST_ID_EXCLUSIVE, "Page unloaded");
    } else if (event == 3) {
        os_signpost_event_emit(log, OS_SIGNPOST_ID_EXCLUSIVE, "Page resumed");
    }
}
