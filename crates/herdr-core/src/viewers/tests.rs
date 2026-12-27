use super::*;
use crate::wire;
use std::cell::Cell;

thread_local! {
    pub(super) static PAINTS: Cell<usize> = const { Cell::new(0) };
}

fn core_with_screen() -> (Arc<Core>, u32, std::path::PathBuf) {
    let root = crate::test_tmp().join(format!("hc-resize-{}", crate::platform::random_hex()));
    let paths = crate::paths::Paths {
        socket: root.join("core.sock"),
        holder_socket: root.join("holder.sock"),
        state: root.clone(),
        config: root.join("config.toml"),
    };
    paths.create_dirs().unwrap();
    let core = Core::start(paths, crate::api::CoreInfo { id: "test".into(), name: "test".into() }).unwrap();
    let id = {
        let mut st = core.lock();
        let id = st
            .reg
            .create(
                crate::terminals::NewTerminal { argv: vec!["sh".into()], cols: 80, rows: 24, ..Default::default() },
                0,
            )
            .unwrap();
        st.screens.insert(id, ghostty_vt::Terminal::new(80, 24, 1 << 20));
        id
    };
    (core, id, root)
}

/// A full-screen program that printed to the right edge, and a viewer that sizes it.
fn full_screen_program() -> (Arc<Core>, u32, Arc<Conn>, u32, std::path::PathBuf) {
    let (core, id, root) = core_with_screen();
    let conn = Arc::new(Conn::default());
    let request = AttachRequest {
        observe: false,
        resize_notifications: false,
        size_control: true,
        history: 0,
        size: (80, 24),
        display: Display::default(),
        resumed: false,
    };
    let channel = core.attach(&conn, id, request).unwrap();
    core.output(&mut core.lock(), id, format!("\x1b[?1049h\x1b[H{}", "=".repeat(80)).as_bytes());
    (core, id, conn, channel, root)
}

fn grid(core: &Core, id: u32) -> ((u16, u16), usize) {
    let st = core.lock();
    let rec = &st.reg.terminals[&id];
    assert_eq!((rec.cols, rec.rows), st.screens[&id].size());
    ((rec.cols, rec.rows), st.screens[&id].plain_text().matches('=').count())
}

#[test]
fn a_full_screen_program_that_misses_a_brief_shrink_keeps_its_cells() {
    let (core, id, conn, channel, root) = full_screen_program();
    core.viewer_resize(&conn, channel, 40, 24);
    let narrow = grid(&core, id);
    core.viewer_resize(&conn, channel, 80, 24);
    core.output(&mut core.lock(), id, b"\x1b[2;1Hlate");
    let back = grid(&core, id);
    crate::runtime::tests::remove_root(root);
    assert_eq!((narrow, back), (((80, 24), 80), ((80, 24), 80)));
}

#[test]
fn the_grid_of_a_full_screen_program_shrinks_with_its_next_output() {
    let (core, id, conn, channel, root) = full_screen_program();
    core.viewer_resize(&conn, channel, 40, 24);
    core.output(&mut core.lock(), id, b"\x1b[2;1Hnext");
    let after = grid(&core, id);
    crate::runtime::tests::remove_root(root);
    assert_eq!(after, ((40, 24), 40));
}

#[test]
fn the_grid_of_a_silent_full_screen_program_shrinks_at_the_deadline() {
    let (core, id, conn, channel, root) = full_screen_program();
    core.viewer_resize(&conn, channel, 40, 24);
    let now = tokio::time::Instant::now();
    core.settle_silent_grids(&mut core.lock(), now);
    let early = grid(&core, id).0;
    core.settle_silent_grids(&mut core.lock(), now + SILENT_SHRINK_WAIT);
    let late = grid(&core, id).0;
    crate::runtime::tests::remove_root(root);
    assert_eq!([early, late], [(80, 24), (40, 24)]);
}

#[test]
fn growing_a_shell_and_programs_with_size_reports_shrink_at_once() {
    let (core, id, conn, channel, root) = full_screen_program();
    core.viewer_resize(&conn, channel, 90, 24);
    let grown = grid(&core, id).0;
    core.output(&mut core.lock(), id, b"\x1b[?2048h");
    core.viewer_resize(&conn, channel, 70, 24);
    let reported = grid(&core, id).0;
    core.output(&mut core.lock(), id, b"\x1b[?2048l\x1b[?1049l");
    core.viewer_resize(&conn, channel, 60, 24);
    let shell = grid(&core, id).0;
    crate::runtime::tests::remove_root(root);
    assert_eq!([grown, reported, shell], [(90, 24), (70, 24), (60, 24)]);
}

#[test]
fn resize_drags_serialize_nothing_without_observers_and_only_latest_when_stalled() {
    let (core, id, root) = core_with_screen();
    let leader = Arc::new(Conn::default());
    let request = |observe, resize_notifications| AttachRequest {
        observe,
        resize_notifications,
        size_control: false,
        history: 0,
        size: (80, 24),
        display: Display::default(),
        resumed: false,
    };
    let channel = core.attach(&leader, id, request(false, false)).unwrap();
    PAINTS.set(0);
    for cols in 81..100 {
        core.viewer_resize(&leader, channel, cols, 24);
    }
    assert_eq!(PAINTS.get(), 0, "desktop-only drags must not serialize paints");
    let observer = Arc::new(Conn::default());
    let observed = core.attach(&observer, id, request(true, true)).unwrap();
    observer.with(|out| {
        out.resume(observed);
        out.data(observed, &vec![b'x'; wire::WINDOW]);
        while out.next_frame().is_some() {}
    });
    PAINTS.set(0);
    for cols in 100..200 {
        core.viewer_resize(&leader, channel, cols, 24);
        core.prepare_repaints(&observer);
    }
    assert_eq!(PAINTS.get(), 0, "no serialization while credit stalled");
    observer.with(|out| {
        assert_eq!(out.queued(observed), 0, "no obsolete paints accumulated");
        assert!(out.next_frame().is_none());
        out.credit(observed, wire::WINDOW);
    });
    core.prepare_repaints(&observer);
    assert_eq!(PAINTS.get(), 1);
    observer.with(|out| {
        let frame = out.next_frame().unwrap();
        assert_eq!(frame[4], wire::RESIZE);
        assert_eq!(&frame[wire::HEADER..], &[199, 0, 24, 0]);
        let frame = out.next_frame().unwrap();
        assert_eq!(frame[4], wire::DATA);
        assert_eq!(frame[wire::HEADER], 0x18, "cancel a partial old-grid sequence");
    });
    core.prepare_repaints(&observer);
    assert_eq!(PAINTS.get(), 1, "unchanged grid is not repainted twice");
    // Exit before the writer next wakes must still deliver the final screen.
    core.viewer_resize(&leader, channel, 200, 24);
    core.record_finish(&mut core.lock(), id, proto::Exit { code: Some(0), signal: None }, "exited");
    observer.with(|out| {
        let size = out.next_frame().expect("final resize");
        assert_eq!(size[4], wire::RESIZE);
        assert_eq!(&size[wire::HEADER..], &[200, 0, 24, 0]);
        assert_eq!(out.next_frame().unwrap()[4], wire::DATA);
        while let Some(frame) = out.next_frame() {
            if frame[4] == wire::CLOSE {
                break;
            }
        }
    });
    drop(core);
    crate::runtime::tests::remove_root(root);
}

#[test]
fn a_writer_with_no_repaint_waiting_does_not_wait_for_the_state_lock() {
    let root = crate::test_tmp().join(format!("hc-repaint-lock-{}", crate::platform::random_hex()));
    let paths = crate::paths::Paths {
        socket: root.join("core.sock"),
        holder_socket: root.join("holder.sock"),
        state: root.clone(),
        config: root.join("config.toml"),
    };
    paths.create_dirs().unwrap();
    let core = Core::start(paths, crate::api::CoreInfo { id: "test".into(), name: "test".into() }).unwrap();
    let viewer = Arc::new(Conn::default());
    // Stands in for output being parsed.
    let parsing = core.lock();
    let (done, prepared) = std::sync::mpsc::channel();
    let c = core.clone();
    let writer = std::thread::spawn(move || {
        c.prepare_repaints(&viewer);
        done.send(()).unwrap();
    });
    let waited = prepared.recv_timeout(std::time::Duration::from_secs(2));
    drop(parsing);
    writer.join().unwrap();
    assert_eq!(waited, Ok(()));
    drop(core);
    let _ = std::fs::remove_dir_all(root);
}
