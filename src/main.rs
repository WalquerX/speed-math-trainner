use eframe::egui;
mod game;
use crate::game::{Answer, Game, GameDifficulty, GameState, GameType, Problem};

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "Speed Math",
        native_options,
        Box::new(|_| Ok(Box::new(App::default()))),
    )
}
pub struct App {
    game: Game,
    current_answer: String,
    current_numerator: String,
    current_denominator: String,
    is_new_best: bool,
}

impl Default for App {
    fn default() -> Self {
        let mut game = Game::new();
        let _ = game.generate_problem();
        Self {
            game,
            current_answer: "".to_string(),
            current_numerator: String::new(), // TODO: consider making it optional and use a struct for fraction
            current_denominator: String::new(),
            is_new_best: false,
        }
    }
}

impl App {
    /// Called once before the first frame.
    pub fn new(_: &eframe::CreationContext<'_>) -> Self {
        Default::default()
    }

    fn switch_game(&mut self, game_type: GameType, difficulty: GameDifficulty) {
        self.game.reset_round();
        self.game.current_type = game_type;
        self.game.current_difficulty = difficulty;
        self.game.generate_problem();
        self.is_new_best = false;
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint();

        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            // egui::menu::bar(ui, |ui| {
            //     egui::widgets::global_theme_preference_buttons(ui);
            // });

            egui::menu::bar(ui, |ui| {
                // Game type selection
                ui.menu_button("Game Type", |ui| {
                    if ui.button("Addition").clicked() {
                        self.switch_game(GameType::Addition, self.game.current_difficulty);
                    }
                    if ui.button("Subtraction").clicked() {
                        self.switch_game(GameType::Subtraction, self.game.current_difficulty);
                    }
                    if ui.button("Multiplication").clicked() {
                        self.switch_game(GameType::Multiplication, self.game.current_difficulty);
                    }
                    if ui.button("Division").clicked() {
                        self.switch_game(GameType::Division, self.game.current_difficulty);
                    }
                    if ui.button("Fraction Addition").clicked() {
                        self.switch_game(GameType::FractionAddition, self.game.current_difficulty);
                    }
                    if ui.button("Fraction Subtraction").clicked() {
                        self.switch_game(
                            GameType::FractionSubtraction,
                            self.game.current_difficulty,
                        );
                    }
                });

                // Difficulty selection
                ui.menu_button("Difficulty", |ui| {
                    if ui.button("Basic").clicked() {
                        self.switch_game(self.game.current_type, GameDifficulty::Basic);
                    }
                    if ui.button("Medium").clicked() {
                        self.switch_game(self.game.current_type, GameDifficulty::Medium);
                    }
                    if ui.button("Hard").clicked() {
                        self.switch_game(self.game.current_type, GameDifficulty::Hard);
                    }
                    if ui.button("Mastery").clicked() {
                        self.switch_game(self.game.current_type, GameDifficulty::Mastery);
                    }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::widgets::global_dark_light_mode_switch(ui);
                });
            });
        });

        egui::SidePanel::left("my_left_panel").show(ctx, |ui| {
            ui.heading("Game Levels");
            ui.add_space(10.0);

            let game_types = [
                ("Addition", GameType::Addition),
                ("Subtraction", GameType::Subtraction),
                ("Multiplication", GameType::Multiplication),
                ("Division", GameType::Division),
                ("Fraction Addition", GameType::FractionAddition),
                ("Fraction Subtraction", GameType::FractionSubtraction),
            ];

            let difficulties = [
                ("Basic", GameDifficulty::Basic, 100), // Score threshold for golden stars
                ("Medium", GameDifficulty::Medium, 200),
                ("Hard", GameDifficulty::Hard, 300),
                ("Mastery", GameDifficulty::Mastery, 400),
            ];

            for (game_name, game_type) in game_types.iter() {
                let is_current = *game_type == self.game.current_type;
                egui::CollapsingHeader::new(*game_name)
                    .default_open(is_current)
                    .show(ui, |ui| {
                        for (difficulty_name, difficulty, threshold) in difficulties.iter() {
                            ui.horizontal(|ui| {
                                if ui.button(*difficulty_name).clicked() {
                                    self.switch_game(*game_type, *difficulty);
                                }

                                // Add space between difficulty name and stars
                                ui.add_space(10.0);

                                // Get stars for this specific game type and difficulty
                                let stars = self.game.get_stars(*game_type, *difficulty);

                                // Draw 10 stars
                                //let score = self.session.get_score(game_type, difficulty);
                                let score = 10u32;
                                for i in 0..10 {
                                    let star_color = if i < stars {
                                        egui::Color32::GOLD
                                    } else {
                                        egui::Color32::GRAY
                                    };

                                    ui.label(egui::RichText::new("★").color(star_color).size(16.0));
                                }
                            });
                        }
                    });
                ui.add_space(5.0);
            }
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Speed Math");

            ui.horizontal(|ui| {
                ui.label("Score: ");
                ui.label(self.game.score.to_string());
                ui.separator();
                ui.label("Best: ");
                ui.label(
                    self.game
                        .get_high_score(self.game.current_type, self.game.current_difficulty)
                        .to_string(),
                );
            });

            ui.add_space(20.0);

            if let Some(problem) = &self.game.current_problem {
                ui.heading(&problem.problem);

                if self.game.game_state == GameState::Playing {
                    let elapsed = chrono::Utc::now()
                        .signed_duration_since(problem.created_at)
                        .num_milliseconds();
                    ui.label(
                        egui::RichText::new(format!("{:.1}s", elapsed as f64 / 1000.0))
                            .size(32.0)
                            .color(if elapsed < 3000 {
                                egui::Color32::GREEN
                            } else if elapsed < 7000 {
                                egui::Color32::YELLOW
                            } else {
                                egui::Color32::RED
                            }),
                    );
                }

                match self.game.game_state {
                    GameState::NotStarted => {
                        if ui.button("Start Round").clicked() {
                            self.game.generate_problem();
                            self.game.game_state = GameState::Playing;
                            ctx.memory_mut(|mem| mem.request_focus(egui::Id::new("answer_input")));
                        }
                    }
                    GameState::Playing => {
                        match self.game.current_type {
                            GameType::Addition
                            | GameType::Subtraction
                            | GameType::Multiplication
                            | GameType::Division => {
                                let response = ui.add(
                                    egui::TextEdit::singleline(&mut self.current_answer)
                                        .id(egui::Id::new("answer_input")),
                                );

                                for _ in 0..self.game.problems_per_round {
                                    if response.changed() {
                                        if let Ok(user_answer) = self.current_answer.parse::<i32>()
                                        {
                                            if self.game.check_answer(&Answer::Integer(user_answer))
                                            {
                                                self.current_answer.clear();

                                                if self.game.is_round_completed() {
                                                    // Update high score when round completes
                                                    let prev_best = self.game.get_high_score(
                                                        self.game.current_type,
                                                        self.game.current_difficulty,
                                                    );
                                                    self.is_new_best = self.game.score > prev_best;
                                                    self.game.update_high_score();
                                                    self.game.game_state = GameState::RoundComplete;
                                                } else {
                                                    self.game.generate_problem();
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            GameType::FractionAddition | GameType::FractionSubtraction => {
                                let mut should_check = false;

                                ui.horizontal(|ui| {
                                    let numerator_response =
                                        ui.text_edit_singleline(&mut self.current_numerator);

                                    ui.label("/");

                                    let denominator_response =
                                        ui.text_edit_singleline(&mut self.current_denominator);

                                    should_check = numerator_response.changed()
                                        || denominator_response.changed();
                                });

                                if should_check {
                                    if let (Ok(num), Ok(den)) = (
                                        self.current_numerator.parse::<i32>(),
                                        self.current_denominator.parse::<i32>(),
                                    ) {
                                        if den != 0 {
                                            // Avoid division by zero

                                            let user_answer = Answer::Fraction {
                                                numerator: num,

                                                denominator: den,
                                            };

                                            if self.game.check_answer(&user_answer) {
                                                self.current_numerator.clear();
                                                self.current_denominator.clear();
                                                self.game.generate_problem();
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    GameState::RoundComplete => {
                        if self.is_new_best {
                            ui.heading(
                                egui::RichText::new("🏆 New Best Score!")
                                    .color(egui::Color32::GOLD)
                                    .size(28.0),
                            );
                        } else {
                            ui.heading("Round Completed!");
                        }
                        ui.label(format!("Final Score: {} points", self.game.score));

                        // Show average time per problem
                        let total_time_ms: i64 = self
                            .game
                            .round_problems
                            .iter()
                            .filter_map(|p| p.get_time_ms())
                            .sum();
                        let avg_time = total_time_ms as f64 / self.game.problems_per_round as f64;
                        ui.label(format!("Average time: {:.0} ms", avg_time));
                        ui.add_space(10.0);
                        ui.heading("Problem Report");
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for (i, p) in self.game.round_problems.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.label(format!("{}.", i + 1));
                                    ui.label(&p.problem);
                                    ui.label(format!("= {}", p.answer));
                                    if let Some(ms) = p.get_time_ms() {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{:.1}s",
                                                ms as f64 / 1000.0
                                            ))
                                            .color(
                                                if ms < 3000 {
                                                    egui::Color32::GREEN
                                                } else if ms < 7000 {
                                                    egui::Color32::YELLOW
                                                } else {
                                                    egui::Color32::RED
                                                },
                                            ),
                                        );
                                    }
                                });
                            }
                        });

                        if ui.button("Play Again").clicked() {
                            self.game.reset_round();
                            self.is_new_best = false;
                        }
                    }
                }
            } else {
                self.game.generate_problem();
            }
        });
    }
}

// test
// generate game
// answer
// check answer
// update score

// create a new game selecting the type of game and its difficulty. The game type can be addition,
// subtraction, multiplication, or division. The difficulty can be basics, medium, hard or mastery.
// for addition basics, the numbers are between 1 and 9 inclusive.
// for addition medium, the numbers are between 10 and 99 inclusive.
// for addition hard, the numbers are between 100 and 999 inclusive.
// for addition mastery, the numbers are between 1000 and 9999 inclusive.
