//! Opt-in, repeatable rendering checks. Never writes user preferences.
use super::*;
use std::time::Instant;

pub async fn screens(gs: &mut GameState, renderer: &PixelRenderer, ui: &PixelUi, dir: &str) {
    gs.paused = false;
    for (name, state) in [
        ("vitoria", MatchOutcome::Victory),
        ("derrota", MatchOutcome::Defeat),
    ] {
        gs.outcome = state;
        next_frame().await;
        renderer.render(gs, ui, false, false);
        get_screen_data().export_png(&format!("{dir}/{name}.png"));
    }
    gs.outcome = MatchOutcome::Ongoing;
    gs.return_to_menu();
    gs.options_tab = OptionsTab::Controls;
    gs.menu_cursor = 0;
    for (name, page) in [
        ("controles", MenuPage::Options),
        ("batalha", MenuPage::Battle),
        ("contra", MenuPage::Versus),
        ("coop", MenuPage::Coop),
    ] {
        gs.menu_page = page;
        next_frame().await;
        renderer.render(gs, ui, false, false);
        get_screen_data().export_png(&format!("{dir}/{name}.png"));
    }
    // Advance a true versus timeline in the isolated screenshot session.
    gs.cfg.stage = stages::StageTheme::AutumnLake;
    gs.relics.remaining = 1;
    gs.start_versus();
    gs.elapsed_secs = INTRO_GRACE_SECS + 1.;
    for tick in 1..=677 {
        gs.fixed_tick(Vec3::ZERO, false, false);
        let name = match tick {
            62 => "antes",
            96 => "anuncio",
            188 => "reliquia",
            676 => "fim",
            _ => continue,
        };
        next_frame().await;
        renderer.render(gs, ui, false, false);
        get_screen_data().export_png(&format!("{dir}/{name}.png"));
    }
    // Two isolated frames with the exact same pose at an integer displacement.
    // Moving only P1 must never change the size or position of P2.
    gs.start_campaign_mission(1);
    gs.elapsed_secs = 10.;
    for (name, lift) in [("escala-chao", 0.), ("escala-alto", 60.)] {
        let p = &mut gs.puppets[0];
        for node in &mut p.nodes {
            node.pos.y += lift;
        }
        for point in p.scarf_a_pts.iter_mut().chain(p.scarf_b_pts.iter_mut()) {
            point.y += lift;
        }
        next_frame().await;
        renderer.render(gs, ui, false, false);
        get_screen_data().export_png(&format!("{dir}/{name}.png"));
    }
    gs.start_campaign_mission(14);
    gs.elapsed_secs = 10.;
    next_frame().await;
    renderer.render(gs, ui, false, false);
    get_screen_data().export_png(&format!("{dir}/titulo-longo.png"));
    gs.start_campaign_mission(20);
    gs.cfg.campaign_clears = (1 << 20) - 1;
    gs.cfg.campaign_resume = 1;
    gs.outcome = MatchOutcome::Victory;
    gs.elapsed_secs = 10.;
    next_frame().await;
    renderer.render(gs, ui, false, false);
    get_screen_data().export_png(&format!("{dir}/campanha-concluida.png"));
    gs.return_to_menu();
    gs.menu_page = MenuPage::Main;
    gs.menu_cursor = 0;
    next_frame().await;
    renderer.render(gs, ui, false, false);
    get_screen_data().export_png(&format!("{dir}/campanha-menu.png"));
}

pub async fn test_match(gs: &mut GameState, renderer: &PixelRenderer, ui: &PixelUi) {
    gs.cfg.visual_style = video::VisualStyle::Stack;
    gs.cfg.stage = stages::StageTheme::AutumnLake;
    gs.start_versus();
    gs.elapsed_secs = INTRO_GRACE_SECS + 1.;
    let mut cpu = Vec::new();
    let mut times = Vec::new();
    let mut replay_frames = 0;
    let start = Instant::now();
    for i in 0..1400 {
        let frame = Instant::now();
        let dir = (gs.puppets[1].nodes[0].pos.x - gs.puppets[0].nodes[0].pos.x).signum();
        let phase = (i as f32 * 0.08).sin();
        let p1 = Vec3::new(-0.45 * dir, phase * 0.39 - 0.09, 0.);
        let p2 = Vec3::new(0.39 * dir, -phase * 0.4 - 0.08, 0.);
        gs.fixed_tick_players(p1, p2, (170..182).contains(&i), (182..195).contains(&i));
        if gs.replay_mode {
            replay_frames += 1;
        }
        let render = Instant::now();
        renderer.render(gs, ui, false, false);
        cpu.push(render.elapsed().as_secs_f64() * 1000.);
        next_frame().await;
        times.push(frame.elapsed().as_secs_f64() * 1000.);
        if gs.outcome != MatchOutcome::Ongoing {
            break;
        }
    }
    let elapsed = start.elapsed().as_secs_f64();
    let n = times.len();
    cpu.sort_by(f64::total_cmp);
    times.sort_by(f64::total_cmp);
    println!("{}x{} frames={} fps={:.1} p95_frame_ms={:.2} render_cpu_ms median={:.2} p95={:.2} replay={} outcome={:?} damage={:?}",
        screen_width(),screen_height(),n,n as f64/elapsed,times[n*95/100],cpu[n/2],cpu[n*95/100],
        replay_frames,gs.outcome,gs.puppets.iter().map(|p|p.total_damage()).collect::<Vec<_>>());
}
