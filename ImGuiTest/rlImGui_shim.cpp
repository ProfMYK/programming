#include "rlImGui/rlImGui.h"

extern "C" {
    void rlImGuiSetup_C(bool dark) { rlImGuiSetup(dark); }
    void rlImGuiBegin_C(void) { rlImGuiBegin(); }
    void rlImGuiEnd_C(void) { rlImGuiEnd(); }
    void rlImGuiShutdown_C(void) { rlImGuiShutdown(); }
}
