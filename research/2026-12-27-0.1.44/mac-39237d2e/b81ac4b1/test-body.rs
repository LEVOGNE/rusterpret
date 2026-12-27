fn an_analysis_process_that_cannot_start_is_answered_without_the_sentence_about_the_limit() {
    if !Ground::runs("the test", &["process-control"]) {
        return;
    }
    let gate = Gate::open();
    let directory = Live::directory("memory-unstarted");
    let site = directory.join("site");
    Live::put(&site.join("index.rs"), Live::DOUBLED.as_bytes());
    Live::put(
        &site.join("ok.rs"),
        b"pub fn run(x: i32) -> i32 {\n    x * 2\n}\n",
    );
    let own = directory.join("own").join("rusterpret");
    fs::create_dir_all(own.parent().expect("the folder of the copy")).expect("that folder");
    fs::copy(Live::server().get_program(), &own).expect("a copy of the program");
    let mut command = Live::plain_of(Command::new(&own));
    command
        .current_dir(&site)
        .args(["--analysis-memory", "4096", "--port", "0"])
        .env("RUSTERPRET_GATE", &gate.address)
        .env("RUSTERPRET_TOKEN", Live::TOKEN);
    let live = Live::launch(command, directory, site.join("index.rs"));
    let served = live.through(&gate, "/ok?x=4", "ok.rs");
    assert_eq!((served.status, served.body.as_str()), (200, "8"));
    fs::remove_file(&own).expect("the program is gone");
    fs::write(
        live.site("ok.rs"),
        "pub fn run(x: i32) -> i32 {\n    x * 3\n}\n",
    )
    .expect("edit");
    let ended = thread::scope(|scope| {
        let reply = scope.spawn(|| live.get("/ok?x=4"));
        gate.next("ok.rs").answer("abort");
        reply.join().expect("request")
    });
    assert_eq!(ended.status, 503, "{}", ended.body);
    let unstarted = gate.waved(|| live.get("/ok?x=4"));
    assert_eq!(unstarted.status, 503, "{}", unstarted.body);
    assert!(
        !unstarted.body.contains("It may have reached its limit"),
        "{}",
        unstarted.body
    );
    assert!(
        unstarted.body.contains("(exit status: 127)")
            || unstarted
                .body
                .contains("the analysis process cannot be started"),
        "{}",
        unstarted.body
    );
}
