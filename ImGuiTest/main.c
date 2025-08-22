#include <raylib.h>
#define CIMGUI_DEFINE_ENUMS_AND_STRUCTS
#include <cimgui/cimgui.h>

// Shim declarations
void rlImGuiSetup_C(int dark);
void rlImGuiBegin_C(void);
void rlImGuiEnd_C(void);
void rlImGuiShutdown_C(void);

int main(void) {
    InitWindow(800, 600, "cimgui + raylib");
    rlImGuiSetup_C(1);

    while (!WindowShouldClose()) {
        BeginDrawing();
        ClearBackground(RAYWHITE);

        rlImGuiBegin_C();
        igText("Hello from cimgui + raylib!");
        rlImGuiEnd_C();

        EndDrawing();
    }

    rlImGuiShutdown_C();
    CloseWindow();
    return 0;
}
