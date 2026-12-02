//! Native UI worker: one request/response per line over private parent-owned pipes.
//! No listener, credentials in command-line arguments, or payload logging.
use beeper_native_core::session::{reply,Session};
use std::io::{self,BufRead,Write};
const MAX_LINE: usize = 8 * 1024 * 1024;
fn main() -> io::Result<()> {
    let input=io::stdin();
    let mut reader=input.lock();
    let stdout=io::stdout();
    let mut writer=stdout.lock();
    let mut session=Session::default();
    let mut line=Vec::new();
    loop {
        let (take, finished, over) = {
            let buf=reader.fill_buf()?;
            if buf.is_empty() { break; }
            let newline=buf.iter().position(|b|*b==b'\n');
            let take=newline.map_or(buf.len(),|n|n+1);
            let over=line.len().saturating_add(take)>MAX_LINE;
            if !over { line.extend_from_slice(&buf[..take]); }
            (take,newline.is_some(),over)
        };
        reader.consume(take);
        if over {
            writer.write_all(b"{\"version\":1,\"ok\":false,\"error\":\"request_too_large\"}\n")?;
            writer.flush()?;
            return Ok(());
        }
        if finished {
            let response=reply(&mut session,&line);
            serde_json::to_writer(&mut writer,&response).map_err(io::Error::other)?;
            writer.write_all(b"\n")?;
            writer.flush()?;
            line.clear();
        }
    }
    Ok(())
}
