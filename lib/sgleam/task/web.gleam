/// Executes tasks in a web host. HTTP is performed by the playground worker;
/// native/CLI hosts without this capability return NetworkError.
import sgleam/system
import sgleam/task.{type Body, type HttpError, type Task}

@external(javascript, "../../sgleam/sgleam_ffi.mjs", "http_request")
fn request_raw(
  method: String,
  url: String,
  content_type: String,
  content: String,
  has_body: Bool,
) -> #(Int, String)

fn request(
  method: String,
  url: String,
  body: Body,
) -> Result(String, HttpError) {
  let #(content_type, content, has_body) = case body {
    task.EmptyBody -> #("", "", False)
    task.StringBody(content_type, content) -> #(content_type, content, True)
  }
  let #(status, content) =
    request_raw(method, url, content_type, content, has_body)
  case status {
    -1 -> Error(task.BadUrl(url))
    -2 -> Error(task.Timeout)
    _ if status <= 0 -> Error(task.NetworkError)
    _ if status >= 200 && status < 300 -> Ok(content)
    _ -> Error(task.BadStatus(status))
  }
}

/// Interprets zero or one final messages. Requests run sequentially.
pub fn messages(program: Task(a)) -> List(a) {
  case program {
    task.None -> []
    task.Done(value) -> [value]
    task.Get(url, next) ->
      messages(next(request("GET", url, task.empty_body())))
    task.Post(url, body, next) -> messages(next(request("POST", url, body)))
    task.WakeUp(delay_ms, next) -> {
      system.sleep(delay_ms)
      messages(next(Nil))
    }
  }
}

/// Executes a task that must produce a final value, as a Task-returning main.
pub fn value(program: Task(a)) -> a {
  case messages(program) {
    [value] -> value
    _ -> panic as "Web executor: task finished without a value"
  }
}
