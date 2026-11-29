use engine::{
    engine::{Engine, MainFunction},
    gleam::Project,
    quickjs::QuickJsEngine,
};

fn run(source: &str, mock: &str) {
    let mut project = Project::default();
    project.write_source("web_test.gleam", source);
    project
        .compile(false)
        .expect("compile web interpreter example");
    project.write_out("http_mock.mjs", mock);
    QuickJsEngine::new(project.fs)
        .expect("runtime")
        .run_main("web_test", MainFunction::Main)
        .expect("web interpreter");
}

#[test]
fn web_interpreter_maps_results_composes_requests_and_waits() {
    run(
        r#"
import sgleam/task
import sgleam/task/web
@external(javascript, "./http_mock.mjs", "setup")
fn setup() -> Nil
@external(javascript, "./http_mock.mjs", "verify")
fn verify() -> Nil
pub fn main() {
  setup()
  let assert [] = web.messages(task.none())
  let assert [42] = web.messages(task.done(42))
  let assert [Ok("Olá")] = web.messages(task.get("/ok", task.done))
  let assert [Ok("")] = web.messages(task.get("/empty", task.done))
  let assert [Error(task.BadUrl("/bad"))] = web.messages(task.get("/bad", task.done))
  let assert [Error(task.Timeout)] = web.messages(task.get("/timeout", task.done))
  let assert [Error(task.NetworkError)] = web.messages(task.get("/network", task.done))
  let assert [Error(task.BadStatus(404))] = web.messages(task.get("/missing", task.done))
  let assert [Error(task.BadStatus(500))] = web.messages(task.get("/error", task.done))
  let program = {
    use body <- task.get("/ok")
    let assert Ok(body) = body
    use sent <- task.post("/notes", task.string_body("text/plain", body))
    let assert Ok("saved") = sent
    use _ <- task.wake_up(12)
    task.done("finished")
  }
  let assert "finished" = web.value(program)
  let assert [Ok("saved")] = web.messages(task.post("/empty-post", task.empty_body(), task.done))
  verify()
}
"#,
        r#"
let calls = [], sleeps = [];
export function setup() {
  sgleam.http_request = (method, url, mime, body, hasBody) => {
    calls.push([method, url, mime, body, hasBody]);
    if (method === "POST") return [201, "saved"];
    return ({"/ok": [200, "Olá"], "/empty": [204, ""], "/bad": [-1, ""],
      "/timeout": [-2, ""], "/network": [-3, ""], "/missing": [404, ""],
      "/error": [500, ""]})[url];
  };
  sgleam.sleep = ms => sleeps.push(ms);
}
export function verify() {
  if (calls.length !== 10 || JSON.stringify(sleeps) !== "[12]") throw new Error(JSON.stringify({calls, sleeps}));
  if (JSON.stringify(calls[8]) !== JSON.stringify(["POST", "/notes", "text/plain", "Olá", true])) throw new Error("POST body lost");
  if (JSON.stringify(calls[9]) !== JSON.stringify(["POST", "/empty-post", "", "", false])) throw new Error("EmptyBody changed");
}
"#,
    );
}

#[test]
fn app_run_uses_real_host_after_render_and_routes_response_to_update() {
    run(
        r#"
import sgleam/show/app
import sgleam/show/text
import sgleam/task
@external(javascript, "./http_mock.mjs", "setup")
fn setup() -> Nil
@external(javascript, "./http_mock.mjs", "verify")
fn verify() -> Nil
type Msg { Recebidos(Result(String, task.HttpError)) }
pub fn main() {
  setup()
  app.create(fn() {
    let pedido = { use result <- task.get("emails.txt") task.done(Recebidos(result)) }
    #("Carregando", pedido)
  }, fn(model) { text.new(model) |> text.done }, fn(_, msg) {
    case msg {
      Recebidos(Ok(content)) -> #(content, task.none())
      Recebidos(Error(_)) -> #("Falhou", task.none())
    }
  }) |> app.stop_when(fn(model) { model != "Carregando" }) |> app.run
  verify()
}
"#,
        r#"
let log = [];
export function setup() {
  sgleam.draw_view = html => log.push(html);
  sgleam.http_request = (method, url) => {
    if (method !== "GET" || url !== "emails.txt" || log.length !== 1 || !log[0].includes("Carregando")) throw new Error("Requested before render");
    log.push("GET");
    return [200, "ana@uem.br"];
  };
}
export function verify() {
  if (log.length !== 3 || log[1] !== "GET" || !log[2].includes("ana@uem.br")) throw new Error(JSON.stringify(log));
}
"#,
    );
}
