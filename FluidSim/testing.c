#include <raylib.h>
#include <raymath.h>
#include <math.h>
#include <stdlib.h>
#include <stdio.h>
#include <time.h>
#define CIMGUI_DEFINE_ENUMS_AND_STRUCTS
#include <cimgui/cimgui.h>

void rlImGuiSetup_C(int dark);
void rlImGuiBegin_C(void);
void rlImGuiEnd_C(void);
void rlImGuiShutdown_C(void);

#define MAX(a,b) ((a) > (b) ? (a) : (b))
#define MIN(a,b) ((a) < (b) ? (a) : (b))

#define W 1500
#define H 1000

float gravity = 0;
#define numOfParticles 1089
float particleSpacing = 10;

Vector2 positions[numOfParticles];
Vector2 predictedPositions[numOfParticles];
Vector2 velocities[numOfParticles];
float   densities[numOfParticles];
Color   colors[numOfParticles];
float particleSize = 5;

Vector2 bounds;
float collisionDamping = 0.8;

float smoothingRadius = 300;
float targetDensity = 0.1;
float pressureMultiplier = 0;
const float mass = 100;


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

float randomFloat(float min, float max) {
    return min + (float)rand() / RAND_MAX * (max - min);
}

Vector2 randomPosition() {
    return newVector2(randomFloat(-bounds.x/2, bounds.x/2), randomFloat(-bounds.y/2, bounds.y/2));
}

float SmoothingKernel(float radius, float dst) {
    if (dst >= radius) return 0;
    float volume = (PI * pow(radius, 4)) / 6.0;
    return (radius - dst) * (radius - dst) / volume;
}

float SmoothingKernelDerivative(float radius, float dst) {
    if (dst >= radius) return 0;

    float scale = 12.0 / (pow(radius, 4.0) * PI);
    return (dst - radius) * scale;
}

float CalculateDensity(Vector2 point) {
    float density = 0;

    for (int i = 0; i < numOfParticles; i++) {
        Vector2 position = predictedPositions[i];
        float dst = Vector2Distance(position, point);
        float influence = SmoothingKernel(smoothingRadius, dst);
        density += mass * influence;
    }

    return density;
}

float ConvertDensityToPressure(float density) {
    float densityError = density - targetDensity;
    float pressure = densityError * pressureMultiplier;
    return pressure;
}

float CalculateSharedPressure(float density1, float density2) {
    float pressure1 = ConvertDensityToPressure(density1);
    float pressure2 = ConvertDensityToPressure(density2);
    return (pressure1 + pressure2) / 2.0;
}

Vector2 CalculatePressureForce(int particleIndex) {
    Vector2 pressureForce = Vector2Zero();

    for (int i = 0; i < numOfParticles; i++) {
        if (particleIndex == i) continue;

        Vector2 offset = Vector2Subtract(predictedPositions[i], predictedPositions[particleIndex]);
        float dst = Vector2Length(offset);
        Vector2 dir;
        if (dst == 0) {
            dir = newVector2(randomFloat(0.0, 10.0), randomFloat(0.0, 10.0));
            colors[particleIndex] = RED;
        } else {
            float x = offset.x / dst;
            float y = offset.y / dst;
            dir = (Vector2){x, y};
        }
        // pprintVector2(positions[i]);
        // pprintVector2(positions[particleIndex]);
        // pprintVector2(offset);
        // printf("DST: %f\n", dst);

        float slope = SmoothingKernelDerivative(smoothingRadius, dst);
        float density = densities[i];
        if (density == 0) printf("Density: %f, i: %i, particleIndex: %i\n", density, i, particleIndex);

        float sharedPressure = -CalculateSharedPressure(density, densities[particleIndex]);
        float x = dir.x * sharedPressure * slope * mass / density;
        float y = dir.y * sharedPressure * slope * mass / density;
        Vector2 add = (Vector2){x, y};
        pressureForce = Vector2Add(pressureForce, add);
    }

    return pressureForce;
}

void init() {
    bounds = newVector2(1400, 900);

    int particlesPerRow = (int)sqrt(numOfParticles);
    int particlesPerCol = (numOfParticles - 1) / particlesPerRow + 1;
    float spacing = particleSize * 2 + particleSpacing;

    for (int i = 0; i < numOfParticles; i++) {
        positions[i] = randomPosition();
        // float x = (i % particlesPerRow - (float)particlesPerRow / 2.0 + 0.5) * spacing;
        // float y = (i / particlesPerRow - (float)particlesPerCol / 2.0 + 0.5) * spacing;
        // positions[i] = newVector2(x, y);

        velocities[i] = newVector2(0, 0);
    }

    printf("%f\n", PI);
}

void update() {
    float deltaTime = GetFrameTime();

    for (int i = 0; i < numOfParticles; i++) {
        colors[i] = BLUE;
        velocities[i].y += gravity * deltaTime * 100;
        predictedPositions[i] = Vector2Add(positions[i], Vector2Scale(velocities[i], deltaTime));
    }

    for (int i = 0; i < numOfParticles; i++) {
        densities[i] = CalculateDensity(predictedPositions[i]);
    }

    for (int i = 0; i < numOfParticles; i++) {
        Vector2 pressureForce = CalculatePressureForce(i);
        Vector2 pressureAcceleration = Vector2Scale(pressureForce, 1/densities[i]);
        // velocities[i] = Vector2Add(velocities[i], pressureAcceleration);
        velocities[i] = pressureAcceleration;
    }

    for (int i = 0; i < numOfParticles; i++) {
        positions[i] = Vector2Add(positions[i], Vector2Scale(velocities[i], deltaTime));

        CheckCollisions(&positions[i], &velocities[i]);
        DrawCircleV(positions[i], particleSize, colors[i]);
    }


    DrawRectangleLines(-bounds.x/2, -bounds.y/2, bounds.x, bounds.y, GREEN);
}

int main() {
    srand(time(NULL));
    InitWindow(W, H, "Fluid Sim");
    rlImGuiSetup_C(true);

    SetTargetFPS(120);

    Camera2D camera = {0};
    camera.target = (Vector2){0, 0};
    camera.offset = (Vector2){W/2, H/2};
    camera.rotation = 0;
    camera.zoom = 1.0f;

    init();

    while (!WindowShouldClose()) {
        BeginDrawing();
        ClearBackground(BLACK);
        Vector2 mousePosition = GetMousePosition();
        DrawCircleLinesV(GetMousePosition(), smoothingRadius, RED);

        BeginMode2D(camera);
        update();
        EndMode2D();

        rlImGuiBegin_C();
        igSliderFloat("Gravity", &gravity, 0.0, 10.0, "%.1f", 1.0f);
        igSliderFloat("Particle Spacing", &particleSpacing, 0.0, 100.0, "%.1f", 1.0f);
        igSliderFloat("Smoothing Radius", &smoothingRadius, 0.1, 1000.0, "%.1f", 1.0f);
        igSliderFloat("Target Density", &targetDensity, 0.0, 30.0, "%.01f", 1);
        igSliderFloat("Pressure Multiplier", &pressureMultiplier, 0.0, 1000.0, "%.001f", 1);
        igText("Density: %f", CalculateDensity(Vector2Subtract(mousePosition, (Vector2){W/2, H/2})));
        rlImGuiEnd_C();

        EndDrawing();
    }
    
    rlImGuiShutdown_C(); // shutdown ImGui
    CloseWindow();

    return 0;
}
