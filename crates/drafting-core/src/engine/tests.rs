use super::*;

#[test]
fn test_camera_zoom_smoothness() {
    let mut engine = Engine::new();
    engine.camera.target_scale = 2.0;

    println!("\n--- Terminal Independent Test ---");
    let mut simulated_time = 0u64;

    for i in 0..10 {
        simulated_time += 100_000; // จำลอง 0.1 วินาที
        engine.step(simulated_time);
        println!("Frame {}: Scale = {:.4}", i, engine.camera.scale);
    }

    // ตรวจสอบว่ามันขยับจริงไหม
    assert!(engine.camera.scale > 1.0);
    println!("--- Test Passed! Engine is UI-Independent ---\n");
}
