use crate::dns_tester::{get_dns_providers, get_test_domains, run_all_tests, TestResult};
use eframe::egui;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

#[derive(PartialEq)]
enum TestState {
    Idle,
    Running,
    Completed,
}

enum Message {
    Progress(usize),
    Results(Vec<TestResult>),
}

pub struct DnsSpeedTesterApp {
    state: TestState,
    results: Option<Vec<TestResult>>,
    progress: usize,
    total: usize,
    runtime: tokio::runtime::Runtime,
    receiver: Arc<Mutex<Receiver<Message>>>,
    sender: Sender<Message>,
    expanded_result: Option<usize>,
}

impl DnsSpeedTesterApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let (sender, receiver) = channel();
        Self {
            state: TestState::Idle,
            results: None,
            progress: 0,
            total: 0,
            runtime: tokio::runtime::Runtime::new().unwrap(),
            receiver: Arc::new(Mutex::new(receiver)),
            sender,
            expanded_result: None,
        }
    }

    fn start_test(&mut self, ctx: egui::Context) {
        self.state = TestState::Running;
        self.results = None;
        self.progress = 0;
        self.expanded_result = None;

        let providers = get_dns_providers();
        let domains = get_test_domains();
        self.total = providers.len();

        let sender = self.sender.clone();
        let progress_sender = sender.clone();

        let callback = Arc::new(tokio::sync::Mutex::new(Box::new(move |current: usize, _total: usize| {
            let _ = progress_sender.send(Message::Progress(current));
            ctx.request_repaint();
        }) as Box<dyn FnMut(usize, usize) + Send>));

        self.runtime.spawn(async move {
            let test_results = run_all_tests(providers, domains, callback).await;
            let _ = sender.send(Message::Results(test_results));
        });
    }

    fn check_messages(&mut self) {
        if let Ok(receiver) = self.receiver.try_lock() {
            while let Ok(msg) = receiver.try_recv() {
                match msg {
                    Message::Progress(p) => {
                        self.progress = p;
                    }
                    Message::Results(results) => {
                        self.results = Some(results);
                        self.state = TestState::Completed;
                    }
                }
            }
        }
    }
}

impl eframe::App for DnsSpeedTesterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Check for messages from background tasks
        self.check_messages();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                ui.heading(egui::RichText::new("🌐 DNS Speed Tester").size(32.0));
                ui.add_space(10.0);
                ui.label("Test and compare DNS provider speeds");
                ui.add_space(20.0);
            });

            ui.separator();
            ui.add_space(10.0);

            match self.state {
                TestState::Idle => {
                    ui.vertical_centered(|ui| {
                        ui.add_space(50.0);
                        if ui.add_sized([200.0, 50.0], egui::Button::new(
                            egui::RichText::new("▶ Start Test").size(18.0)
                        )).clicked() {
                            self.start_test(ctx.clone());
                        }
                        ui.add_space(20.0);
                        ui.label("Click to test 10 DNS providers across 5 domains");
                    });
                }
                TestState::Running => {
                    ui.vertical_centered(|ui| {
                        ui.add_space(30.0);
                        ui.label(egui::RichText::new("Testing DNS Providers...").size(20.0));
                        ui.add_space(20.0);
                        
                        let progress_ratio = self.progress as f32 / self.total as f32;
                        let progress_bar = egui::ProgressBar::new(progress_ratio)
                            .text(format!("{} / {}", self.progress, self.total))
                            .animate(true);
                        ui.add_sized([400.0, 30.0], progress_bar);
                        
                        ui.add_space(10.0);
                        ui.spinner();
                    });
                }
                TestState::Completed => {
                    ui.horizontal(|ui| {
                        ui.heading("Results");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("🔄 Test Again").clicked() {
                                self.state = TestState::Idle;
                                self.results = None;
                            }
                        });
                    });

                    ui.add_space(10.0);

                    if let Some(results) = &self.results {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for (rank, result) in results.iter().enumerate() {
                            let frame = egui::Frame::default()
                                .fill(if rank == 0 {
                                    egui::Color32::from_rgb(230, 255, 230)
                                } else {
                                    egui::Color32::from_rgb(245, 245, 245)
                                })
                                .stroke(egui::Stroke::new(1.0, egui::Color32::from_gray(200)))
                                .rounding(5.0)
                                .inner_margin(10.0);

                            frame.show(ui, |ui| {
                                // Main row - clickable
                                let response = ui.horizontal(|ui| {
                                    let medal = match rank {
                                        0 => "🥇",
                                        1 => "🥈",
                                        2 => "🥉",
                                        _ => "  ",
                                    };
                                    
                                    // Rank and medal
                                    ui.label(egui::RichText::new(format!("{}  #{}", medal, rank + 1))
                                        .size(16.0)
                                        .color(egui::Color32::from_gray(80)));
                                    
                                    ui.add_space(5.0);
                                    
                                    // Provider name
                                    ui.label(egui::RichText::new(&result.provider)
                                        .size(18.0)
                                        .strong()
                                        .color(egui::Color32::from_gray(20)));
                                    
                                    // Speed on the right
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if let Some(avg) = result.avg_time {
                                            ui.label(egui::RichText::new(format!("{:.2} ms", avg))
                                                .size(18.0)
                                                .strong()
                                                .color(if rank == 0 {
                                                    egui::Color32::from_rgb(0, 150, 0)
                                                } else if rank < 3 {
                                                    egui::Color32::from_rgb(50, 120, 50)
                                                } else {
                                                    egui::Color32::from_gray(60)
                                                }));
                                        } else {
                                            ui.label(egui::RichText::new("Failed")
                                                .size(16.0)
                                                .color(egui::Color32::from_rgb(200, 0, 0)));
                                        }
                                    });
                                }).response;

                                // Make the whole row clickable
                                if response.interact(egui::Sense::click()).clicked() {
                                    if self.expanded_result == Some(rank) {
                                        self.expanded_result = None;
                                    } else {
                                        self.expanded_result = Some(rank);
                                    }
                                }

                                // Show details
                                if result.avg_time.is_some() {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(format!("Min: {:.2} ms", result.min_time.unwrap_or(0.0)))
                                            .size(13.0)
                                            .color(egui::Color32::from_gray(100)));
                                        ui.label(egui::RichText::new(format!("Max: {:.2} ms", result.max_time.unwrap_or(0.0)))
                                            .size(13.0)
                                            .color(egui::Color32::from_gray(100)));
                                        ui.label(egui::RichText::new(format!("Success: {:.0}%", result.success_rate))
                                            .size(13.0)
                                            .color(egui::Color32::from_gray(100)));
                                    });
                                }

                                // Show DNS IP when expanded
                                if self.expanded_result == Some(rank) {
                                    ui.add_space(5.0);
                                    ui.separator();
                                    ui.add_space(5.0);
                                    
                                    ui.vertical(|ui| {
                                        // Primary DNS
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new("Primary DNS:")
                                                .size(14.0)
                                                .strong()
                                                .color(egui::Color32::from_gray(60)));
                                            
                                            ui.label(egui::RichText::new(&result.primary_ip)
                                                .size(15.0)
                                                .strong()
                                                .color(egui::Color32::from_rgb(0, 100, 200)));
                                            
                                            if ui.button("📋 Copy").clicked() {
                                                ui.output_mut(|o| o.copied_text = result.primary_ip.clone());
                                            }
                                        });
                                        
                                        ui.add_space(3.0);
                                        
                                        // Secondary DNS
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new("Secondary DNS:")
                                                .size(14.0)
                                                .strong()
                                                .color(egui::Color32::from_gray(60)));
                                            
                                            ui.label(egui::RichText::new(&result.secondary_ip)
                                                .size(15.0)
                                                .strong()
                                                .color(egui::Color32::from_rgb(0, 100, 200)));
                                            
                                            if ui.button("📋 Copy").clicked() {
                                                ui.output_mut(|o| o.copied_text = result.secondary_ip.clone());
                                            }
                                        });
                                    });
                                    
                                    ui.add_space(3.0);
                                    ui.label(egui::RichText::new("💡 Click to collapse")
                                        .size(11.0)
                                        .color(egui::Color32::from_gray(120)));
                                } else {
                                    ui.add_space(3.0);
                                    ui.label(egui::RichText::new("💡 Click to see DNS addresses")
                                        .size(11.0)
                                        .color(egui::Color32::from_gray(120)));
                                }
                            });

                            ui.add_space(5.0);
                        }
                    });
                    }
                }
            }
        });

        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
}
