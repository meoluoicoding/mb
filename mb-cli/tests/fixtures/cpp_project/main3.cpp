#include <iostream>
#include <vector>

struct Board {
    int width;
    int height;
    std::vector<int> cells;
};

class Game {
public:
    Game(int w, int h) : board_{w, h, std::vector<int>(w * h, 0)} {}

    void play() {
        for (int i = 0; i < 10; i++) {
            update(i);
        }
    }

private:
    Board board_;

    void update(int turn) {
        for (auto& cell : board_.cells) {
            cell += turn;
        }
    }
};

int main() {
    Game game(8, 8);
    game.play();
    std::cout << "Game over" << std::endl;
    return 0;
}
