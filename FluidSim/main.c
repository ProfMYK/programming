#include <raylib.h>
#include <math.h>
#include <stdlib.h>
#include <stdio.h>
#define CIMGUI_DEFINE_ENUMS_AND_STRUCTS
#include <cimgui/cimgui.h>

#define W 1500
#define H 1000

float gravity = 9.81;
#define numOfParticles 100
float particleSpacing = 10;

Vector2 positions[numOfParticles];
Vector2 velocities[numOfParticles];
float particleSize = 10;

Vector2 bounds;
float collisionDamping = 0.8;

int sign(int x) {
    return (x > 0) - (x < 0);
}

Vector2 newVector2(int x, int y) {
    Vector2 new;
    new.x = x;
    new.y = y;
    return new;
}

void pprintVector2(Vector2 vec) {
    printf("X: %f, Y: %f\n", vec.x, vec.y);
}

void CheckCollisions(Vector2 *position, Vector2 *velocity) {
    Vector2 halfBoundsSize = newVector2(bounds.x / 2 - particleSize, bounds.y / 2 - particleSize);

    if (fabs(position->x) > halfBoundsSize.x) {
        position->x = halfBoundsSize.x * sign(position->x);
        velocity->x *= -1 * collisionDamping;
    } if (fabs(position->y) > halfBoundsSize.y) {
        position->y = halfBoundsSize.y * sign(position->y);
        velocity->y *= -1 * collisionDamping;
    }
}

void init() {
    int particlesPerRow = (int)sqrt(numOfParticles);
    int particlesPerCol = (numOfParticles - 1) / particlesPerRow + 1;
    float spacing = particleSize * 2 + particleSpacing;

    for (int i = 0; i < numOfParticles; i++) {
        float x = (i % particlesPerRow - (float)particlesPerRow / 2.0 + 0.5) * spacing;
        float y = (i / particlesPerRow - (float)particlesPerCol / 2.0 + 0.5) * spacing;
        positions[i] = newVector2(x, y);

        velocities[i] = newVector2(0, 0);
    }

    bounds = newVector2(800, 600);
}

void update() {
    float deltaTime = GetFrameTime();
    for (int i = 0; i < numOfParticles; i++) {
        velocities[i].y += gravity * deltaTime * 100;
        positions[i].y += velocities[i].y * deltaTime;
        CheckCollisions(&positions[i], &velocities[i]);

        DrawCircleV(positions[i], particleSize, BLUE);
    }

    DrawRectangleLines(-bounds.x/2, -bounds.y/2, bounds.x, bounds.y, GREEN);
}

int main() {
    InitWindow(W, H, "Fluid Sim");
    SetTargetFPS(120);

    Camera2D camera = {0};
    camera.target = (Vector2){0, 0};           // "look at" point
    camera.offset = (Vector2){W/2, H/2};       // center of screen
    camera.rotation = 0;
    camera.zoom = 1.0f;

    init();

    while (!WindowShouldClose()) {
        BeginDrawing();
        ClearBackground(BLACK);
        BeginMode2D(camera);

        update();

        EndDrawing();
        EndMode2D();
    }
    
    CloseWindow();

    return 0;
}
