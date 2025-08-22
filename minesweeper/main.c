#include <stdio.h>
#include <raylib.h>
#include <stdlib.h>
#include <time.h>
#include <string.h>

#define MIN(a, b) ((a) < (b) ? (a) : (b))
#define MAX(a, b) ((a) > (b) ? (a) : (b))

#define W 600
#define H 800

#define SquareLength 50
#define GridW (W) / (SquareLength)
#define GridH (H) / (SquareLength)

int grid[GridW][GridH];
int colorGrid[GridW][GridH];
int clickGrid[GridW][GridH];

void fillGrid(int value) {
    for (int x = 0; x < GridW; x++) {
        for (int y = 0; y < GridH; y++) {
            colorGrid[x][y] = 0;
        }
    }
}

void reset() {
    for (int x = 0; x < GridW; x++) {
        for (int y = 0; y < GridH; y++) {
            colorGrid[x][y] = 0;
        }
    }

    for (int x = 0; x < GridW; x++) {
        for (int y = 0; y < GridH; y++) {
            grid[x][y] = 0;
        }
    }

    for (int x = 0; x < GridW; x++) {
        for (int y = 0; y < GridH; y++) {
            clickGrid[x][y] = 0;
        }
    }
}

void chooseRandomMines(int count) {
    for (int i = 0; i < count; i++) {
        int x = rand() % GridW;
        int y = rand() % GridH;

        grid[x][y] = -1;
    }
}

int checkNeighbors(int x, int y) {
    int sum = 0;
    for (int dy = -1; dy <= 1; dy++) {
        for (int dx = -1; dx <= 1; dx++) {
            if (dx == 0 && dy == 0) continue;

            int nx = x + dx;
            int ny = y + dy;

            if (nx >= 0 && nx < GridW && ny >= 0 && ny < GridH) {
                if (grid[nx][ny] == -1) sum++;
            }
        }
    }

    return sum;
}

void unlock(int x, int y) {
    clickGrid[x][y] = 1;
    if (grid[x][y] == 0) {
        for (int dy = -1; dy <= 1; dy++) {
            for (int dx = -1; dx <= 1; dx++) {
                if (dx == 0 && dy == 0) continue;

                int nx = x + dx;
                int ny = y + dy;

                if (nx >= 0 && nx < GridW && ny >= 0 && ny < GridH)
                    if (grid[nx][ny] >= 0 && clickGrid[nx][ny] == 0)
                        unlock(nx, ny);
            }
        }

    }
}

int main() {
    srand((unsigned)time(NULL));

    InitWindow(W, H, "Minesweeper");
    SetTargetFPS(60);

    chooseRandomMines(30);
    for (int x = 0; x < GridW; x++) {
        for (int y = 0; y < GridH; y++) {
            if (grid[x][y] >= 0)
                grid[x][y] = checkNeighbors(x, y);
        }
    }

    bool isGameOver = false;

    Rectangle restartButton = {(W - 300) / 2, (H - 50) / 2, 300, 50};

    while (!WindowShouldClose()) {
        Vector2 mousePos = GetMousePosition();

        int mouseX = mousePos.x / SquareLength;
        int mouseY = mousePos.y / SquareLength;
        colorGrid[mouseX][mouseY] = -2;

        bool mouseOver = CheckCollisionPointRec(mousePos, restartButton);
        bool isClicked = IsMouseButtonPressed(MOUSE_LEFT_BUTTON) && mouseOver;

        BeginDrawing();

        ClearBackground(PINK);
        char *errorText = "If you see this text that means the game is fucked!";
        DrawText(errorText, 50, 50, 16, BLACK);

        if (IsMouseButtonPressed(MOUSE_LEFT_BUTTON)) {
            unlock(mouseX, mouseY);
            if (grid[mouseX][mouseY] == -1) {
                isGameOver = true;
            }
        }

        if (IsMouseButtonPressed(MOUSE_RIGHT_BUTTON)) {
            if (clickGrid[mouseX][mouseY] == 0)
                clickGrid[mouseX][mouseY] = 2;
            else if (clickGrid[mouseX][mouseY] == 2)
                clickGrid[mouseX][mouseY] = 0;
        }

        // Draw Grid
        if (!isGameOver) {
            for (int x = 0; x < GridW; x++) {
                for (int y = 0; y < GridH; y++) {
                    Color c = BLACK;
                    if (colorGrid[x][y] == -2) c = GRAY;
                    if (clickGrid[x][y] ==  1) c = GREEN;
                    if (clickGrid[x][y] ==  2) c = BLUE;
                    if (grid[x][y] == -1 && clickGrid[x][y] == 1) c = RED;
                    DrawRectangle(x*SquareLength, y*SquareLength, SquareLength, SquareLength, c);
                    DrawRectangleLines(x*SquareLength, y*SquareLength, SquareLength, SquareLength, WHITE);

                    if (grid[x][y] > 0 && clickGrid[x][y] == 1) {
                        char num[2];
                        sprintf(num, "%d", grid[x][y]); 

                        int textLength = MeasureText(num, 20);
                        DrawText(num, x*SquareLength + (SquareLength - textLength) / 2, y*SquareLength + (SquareLength - 20) / 2, 20, WHITE);
                    }
                }
            }
        } else {
            ClearBackground(BLACK);
            char* text = "GAME OVER";
            int textLength = MeasureText(text, 40);
            DrawText(text, (W - textLength) / 2, (H - 40) / 2 - 71, 40, WHITE);
            DrawRectangleRec(restartButton, BLUE);
            if (mouseOver)
                DrawRectangleRec(restartButton, DARKBLUE);
            char* buttonText = "RESTART";
            textLength = MeasureText(buttonText, 30);
            DrawText(buttonText, restartButton.x + (restartButton.width - textLength) / 2, restartButton.y + (restartButton.height - 30) / 2, 30, WHITE);

            if (isClicked) {
                reset();
                chooseRandomMines(30);
                for (int x = 0; x < GridW; x++) {
                    for (int y = 0; y < GridH; y++) {
                        if (grid[x][y] >= 0)
                            grid[x][y] = checkNeighbors(x, y);
                    }
                }
                isGameOver = false;
            }
        }

        fillGrid(0);

        EndDrawing();
    }

    CloseWindow();

    return 0;
}
