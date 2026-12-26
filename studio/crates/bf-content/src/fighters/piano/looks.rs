//! The PIANO's look: its first form's ([`PianoLook`], the PIANO ROLL) or its second's ([`Elise`]), whichever fights. Every hook
//! goes to the one of the two, so neither knows of the other.

use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::{Img, RgbF};
use bf_picture::lighting::Lights;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Fx, GlassPx, Look, Payload, Phase, Pic, Spark, Tip};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::ropes::RopeEv;
use bf_picture::ring::state::{BallState, Wave};
use bf_picture::sprite::Mesh;
use bf_picture::title::layout::Layout;
use bf_picture::ui::{DrawLog, HudPart, HudSide};
use bf_picture::{bold, title};

use super::form2::Elise;
use super::look::PianoLook;

/// Which of its looks it wears.
#[derive(Default)]
pub struct PianoLooks {
    first: PianoLook,
    second: Option<Box<Elise>>,
}

impl PianoLooks {
    fn now(&self) -> &dyn Look {
        match &self.second {
            Some(second) => second.as_ref(),
            None => &self.first,
        }
    }
}

impl Look for PianoLooks {
    /// (the VS card is drawn before the fight is known)
    fn form(&mut self, form: i64) {
        self.second = (form == super::form2::FORM).then(Box::default);
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, cfg: &FighterCfg) {
        self.second = if p.bold { Elise::of(p, k) } else { None };
        if self.second.is_none() {
            self.first.setup_as(p, k, cfg);
        }
    }

    fn wear(&mut self, design: u32, painted: Option<&Mesh>) {
        self.first.wear(design, painted);
    }

    fn glass(&self) -> [f64; 3] {
        self.now().glass()
    }

    fn flare_scale(&self) -> f64 {
        self.now().flare_scale()
    }

    fn shards(&self) -> Vec<String> {
        self.now().shards()
    }

    fn spark_big(&self) -> &[&str] {
        self.now().spark_big()
    }

    fn spark_flash(&self) -> &[&str] {
        self.now().spark_flash()
    }

    fn flash_hits(&self) -> &[&str] {
        self.now().flash_hits()
    }

    fn fringe_hits(&self) -> &[&str] {
        self.now().fringe_hits()
    }

    fn quiet_hits(&self) -> &[&str] {
        self.now().quiet_hits()
    }

    fn teleports(&self) -> bool {
        self.now().teleports()
    }

    fn speed_lift(&self) -> bool {
        self.now().speed_lift()
    }

    fn rope_kinds(&self) -> &[(&str, f64)] {
        self.now().rope_kinds()
    }

    fn sprite_k(&self) -> f64 {
        self.now().sprite_k()
    }

    fn block_burst(&self) -> [f64; 3] {
        self.now().block_burst()
    }

    fn block_spark(&self) -> Spark {
        self.now().block_spark()
    }

    fn title_pattern(&self, base: &mut RgbF) {
        self.now().title_pattern(base)
    }

    fn title_own_panel(&self) -> bool {
        self.now().title_own_panel()
    }

    fn title_sticker(&self, side: usize, card: &Layout) -> Option<title::Sticker> {
        self.now().title_sticker(side, card)
    }

    fn hud_colour(&self) -> Option<[f64; 3]> {
        self.now().hud_colour()
    }

    fn wins_colour(&self) -> Option<[f64; 3]> {
        self.now().wins_colour()
    }

    fn title_name_colour(&self) -> Option<[f64; 3]> {
        self.now().title_name_colour()
    }

    fn title_pattern_with(&self, base: &mut RgbF, card: &Layout) {
        self.now().title_pattern_with(base, card)
    }

    fn title_deco(&self, side: usize, card: &Layout) -> Option<(RgbF, Img<f64>)> {
        self.now().title_deco(side, card)
    }

    fn title_worn(&self, side: usize, r: f64) -> Option<[Img<u8>; 2]> {
        self.now().title_worn(side, r)
    }

    fn title_worn_frames(&self) -> usize {
        self.now().title_worn_frames()
    }

    fn title_worn_frame(&self, side: usize, r: f64, i: usize) -> Option<[Img<u8>; 2]> {
        self.now().title_worn_frame(side, r, i)
    }

    fn title_panel_stays(&self) -> bool {
        self.now().title_panel_stays()
    }

    fn title_pattern_frames(&self) -> usize {
        self.now().title_pattern_frames()
    }

    fn title_pattern_frame(&self, base: &mut RgbF, card: &Layout, i: usize, n: usize) {
        self.now().title_pattern_frame(base, card, i, n)
    }

    fn cfg_summary(&self) -> Option<String> {
        self.now().cfg_summary()
    }

    fn title_closeup(&self, r: u32) -> Option<Img<u8>> {
        self.now().title_closeup(r)
    }

    fn sprite(&self, r: u32, yaw: f64, roll: f64) -> Option<Img<u8>> {
        self.now().sprite(r, yaw, roll)
    }

    fn sprite_rolls(&self, kk: usize, roll: f64) -> Vec<f64> {
        self.now().sprite_rolls(kk, roll)
    }

    fn ball(&self, p: &PictureCtx, kk: usize, st: &BallState, t: f64, glass: [f64; 3], roll: f64) -> ([f64; 3], f64) {
        self.now().ball(p, kk, st, t, glass, roll)
    }

    fn extra_sprites(&self) -> Vec<(usize, f64, f64, f64)> {
        self.now().extra_sprites()
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, gl: f64) {
        self.now().state(p, kk, st, t, phase, gl)
    }

    fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        self.now().hides_hp(p, kk, t)
    }

    fn shake(&self, p: &PictureCtx, e: &Event) -> Option<f64> {
        self.now().shake(p, e)
    }

    fn rope(&self, p: &PictureCtx, e: &Event) -> Option<f64> {
        self.now().rope(p, e)
    }

    fn spark(&self, p: &PictureCtx, e: &Event) -> Spark {
        self.now().spark(p, e)
    }

    fn hit_glow(&self, p: &PictureCtx, e: &Event) -> Option<(f64, f64)> {
        self.now().hit_glow(p, e)
    }

    fn fx_setup(&self, p: &PictureCtx, fx: &mut Fx) {
        self.now().fx_setup(p, fx)
    }

    fn fx_event(&self, p: &PictureCtx, fx: &mut Fx, e: &Event) {
        self.now().fx_event(p, fx, e)
    }

    fn fx_after(&self, p: &PictureCtx, fx: &mut Fx) {
        self.now().fx_after(p, fx)
    }

    fn shatters(&self) -> bool {
        self.now().shatters()
    }

    fn own_confetti(&self) -> bool {
        self.now().own_confetti()
    }

    fn takes_ko(&self) -> bool {
        self.now().takes_ko()
    }

    fn squeezes_sprite(&self, p: &PictureCtx, k: usize, st: &BallState, t: f64) -> bool {
        self.now().squeezes_sprite(p, k, st, t)
    }

    fn ko_fx(&self, p: &PictureCtx, fx: &mut Fx, pos: V3) {
        self.now().ko_fx(p, fx, pos)
    }

    fn fx_end(&self, p: &PictureCtx, fx: &mut Fx) {
        self.now().fx_end(p, fx)
    }

    fn light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        self.now().light(p, l, t)
    }

    fn shadows(&self, p: &PictureCtx, st: &BallState, spot: V3) -> Vec<Vec<(f64, f64)>> {
        self.now().shadows(p, st, spot)
    }

    fn shadeless(&self, p: &PictureCtx, kk: usize, st: &BallState) -> bool {
        self.now().shadeless(p, kk, st)
    }

    fn shadows_free(&self, p: &PictureCtx, f: &FrameCtx<'_>, spot: V3) -> Vec<Vec<(f64, f64)>> {
        self.now().shadows_free(p, f, spot)
    }

    fn canvas_first(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        self.now().canvas_first(p, ic, c)
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        self.now().canvas(p, ic, c)
    }

    fn canvas_wave(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, w: &Wave) {
        self.now().canvas_wave(p, ic, c, w)
    }

    fn canvas_after(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        self.now().canvas_after(p, ic, c)
    }

    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        self.now().canvas_overlay(p, f, arr)
    }

    fn items_ball(&self, p: &PictureCtx, f: &FrameCtx<'_>, st: &BallState) -> Vec<(f64, Payload)> {
        self.now().items_ball(p, f, st)
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        self.now().items_free(p, f)
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        self.now().draw_item(p, f, fr, payload)
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        self.now().over_ring(p, f, fr, arr, depth)
    }

    #[allow(clippy::too_many_arguments)] // the hook's signature
    fn draw_shard(
        &self,
        p: &PictureCtx,
        arr: &mut Img<f32>,
        cam: &Cam,
        kind: &str,
        pos: V3,
        rot: f64,
        size: f64,
        curl: f64,
    ) {
        self.now().draw_shard(p, arr, cam, kind, pos, rot, size, curl)
    }

    fn shimmer(&self, p: &PictureCtx, img: &mut Pic, cam: &Cam, t: f64, w: &Wave) {
        self.now().shimmer(p, img, cam, t, w)
    }

    fn shimmer_after(&self, p: &PictureCtx, img: &mut Pic, cam: &Cam, t: f64) {
        self.now().shimmer_after(p, img, cam, t)
    }

    fn glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, drawn: &[DrawnBall]) {
        self.now().glows(p, f, fr, drawn)
    }

    fn fringe(&self, p: &PictureCtx, e: &Event) -> bool {
        self.now().fringe(p, e)
    }

    fn fringe_size(&self, p: &PictureCtx, e: &Event) -> (f64, f64) {
        self.now().fringe_size(p, e)
    }

    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        self.now().after_grade(p, img, f, drawn)
    }

    fn focus_points(&self, p: &PictureCtx, t: f64, st: &BallState) -> Vec<(V3, String)> {
        self.now().focus_points(p, t, st)
    }

    fn bold_status(&self, p: &PictureCtx, t: f64) -> Vec<bold::Status> {
        self.now().bold_status(p, t)
    }

    fn bold_hit_size(&self, p: &PictureCtx, e: &Event, by_damage: bold::HitSize) -> Option<bold::HitSize> {
        self.now().bold_hit_size(p, e, by_damage)
    }

    fn bold_banner(&self, p: &PictureCtx, name: &str, u: f64) -> Option<bold::BannerPlay> {
        self.now().bold_banner(p, name, u)
    }

    fn bold_banner_wait(&self, p: &PictureCtx, name: &str) -> f64 {
        self.now().bold_banner_wait(p, name)
    }

    fn bold_banner_parted(&self, p: &PictureCtx, name: &str) -> Option<bold::BannerParted> {
        self.now().bold_banner_parted(p, name)
    }

    fn needs_the_back(&self) -> Option<f64> {
        self.now().needs_the_back()
    }

    fn bold_banners_more(&self, p: &PictureCtx) -> Vec<(f64, f64, String)> {
        self.now().bold_banners_more(p)
    }

    fn hit_name(&self, p: &PictureCtx, e: &Event) -> Option<&'static str> {
        self.now().hit_name(p, e)
    }

    fn hud_name(&self, p: &PictureCtx, img: &mut Img<u8>, at: (i32, i32), t: f64) {
        self.now().hud_name(p, img, at, t)
    }

    fn bold_banner_over(&self, p: &PictureCtx, img: &mut Img<u8>, at: &bold::BannerAt<'_>) {
        self.now().bold_banner_over(p, img, at)
    }

    fn canvas_albedo(&self, p: &PictureCtx, alb: &mut [V3], c: &CanvasCtx<'_>) {
        self.now().canvas_albedo(p, alb, c)
    }

    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        self.now().canvas_paint(p, col, ic, c)
    }

    fn canvas_hidden(&self, p: &PictureCtx, c: &CanvasCtx<'_>) -> bool {
        self.now().canvas_hidden(p, c)
    }

    fn hides_shard(&self, p: &PictureCtx, cam: &Cam, at: V3, t: f64) -> bool {
        self.now().hides_shard(p, cam, at, t)
    }

    fn shards_behind(&self) -> bool {
        self.now().shards_behind()
    }

    fn ball_tint(&self, p: &PictureCtx, kk: usize, st: &BallState, t: f64, col: V3) -> V3 {
        self.now().ball_tint(p, kk, st, t, col)
    }

    fn ball_glass(&self, p: &PictureCtx, kk: usize, st: &BallState, t: f64, px: &GlassPx, inner: &mut V3) {
        self.now().ball_glass(p, kk, st, t, px, inner)
    }

    #[allow(clippy::too_many_arguments)] // the hook's signature
    fn ball_after_sprite(
        &self,
        p: &PictureCtx,
        kk: usize,
        st: &BallState,
        t: f64,
        arr: &mut Img<f32>,
        s: (f64, f64),
        rp: f64,
    ) {
        self.now().ball_after_sprite(p, kk, st, t, arr, s, rp)
    }

    fn ball_late(&self, p: &PictureCtx, kk: usize, f: &FrameCtx<'_>, st: &BallState) -> bool {
        self.now().ball_late(p, kk, f, st)
    }

    fn rope_press(&self, p: &PictureCtx, s: usize, y: f64, t: f64, pts: &[[f64; 2]], yy: &mut [f64]) {
        self.now().rope_press(p, s, y, t, pts, yy)
    }

    fn rope_give(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        self.now().rope_give(p, s, y, t, u, disp)
    }

    fn rope_events(&self, p: &PictureCtx) -> Vec<RopeEv> {
        self.now().rope_events(p)
    }

    fn after_post(&self, p: &PictureCtx, img: &mut Img<u8>, log: &mut DrawLog, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        self.now().after_post(p, img, log, f, drawn)
    }

    fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        self.now().before_rings(p, f, depth)
    }

    fn hud_alias(&self, p: &PictureCtx, t: f64) -> Option<&'static str> {
        self.now().hud_alias(p, t)
    }

    fn word_gap(&self, p: &PictureCtx, word: &str, t: f64) -> Option<usize> {
        self.now().word_gap(p, word, t)
    }

    fn foe_hud(&self, p: &PictureCtx, img: &mut Img<u8>, part: HudPart, at: &HudSide<'_>, t: f64) -> bool {
        self.now().foe_hud(p, img, part, at, t)
    }

    fn foe_bar_off(&self, p: &PictureCtx, t: f64) -> bool {
        self.now().foe_bar_off(p, t)
    }

    fn ends_number(&self, p: &PictureCtx, t0: f64) -> Option<f64> {
        self.now().ends_number(p, t0)
    }

    fn over_ui(&self, p: &PictureCtx, img: &mut Img<u8>, log: &mut DrawLog, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        self.now().over_ui(p, img, log, f, drawn)
    }

    fn crowd_laugh(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        self.now().crowd_laugh(p, t)
    }

    fn numbers_low(&self, p: &PictureCtx) -> bool {
        self.now().numbers_low(p)
    }

    fn crowd_bow(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        self.now().crowd_bow(p, t)
    }

    fn crowd_wave(&self, p: &PictureCtx, t: f64, at: (f64, f64)) -> Option<(f64, f64)> {
        self.now().crowd_wave(p, t, at)
    }

    fn tip(&self, p: &PictureCtx, t: f64) -> Option<Tip> {
        self.now().tip(p, t)
    }

    fn behind_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        self.now().behind_ring(p, f, arr)
    }

    fn away(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        self.now().away(p, t)
    }

    fn flash_hit(&self, e: &Event) -> Option<bool> {
        self.now().flash_hit(e)
    }

    fn spark_events(&self) -> &[&str] {
        self.now().spark_events()
    }

    fn ball_under(&self, p: &PictureCtx, kk: usize, st: &BallState, t: f64, arr: &mut Img<f32>, cam: &Cam) {
        self.now().ball_under(p, kk, st, t, arr, cam)
    }

    fn ability_hold(&self, p: &PictureCtx, slot: &str) -> Option<f64> {
        self.now().ability_hold(p, slot)
    }

    fn shake_more(&self, p: &PictureCtx, e: &Event) -> Vec<(f64, f64)> {
        self.now().shake_more(p, e)
    }
}
