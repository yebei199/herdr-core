use super::*;
use crate::paths::write_atomic;

pub(super) async fn doc_get(core: Ctx<'_>, p: DocGetParams) -> Result<DocGetResult, RpcError> {
    crate::addr::check_name(&p.name)?;
    Ok(core.lock().docs.get(&p.name).cloned().unwrap_or_default())
}

pub(super) async fn doc_set(core: Ctx<'_>, p: DocSetParams) -> Result<DocSetResult, RpcError> {
    crate::addr::check_name(&p.name)?;
    if serde_json::to_vec(&p.value).map_err(|e| RpcError::invalid_params(e.to_string()))?.len() > 1024 * 1024 {
        return Err(RpcError::invalid_params("document exceeds 1 MiB of JSON"));
    }
    let turn = core.doc_saves.clone().lock_owned().await;
    let core = Arc::clone(core);
    // On its own once it starts, so a caller that leaves cannot part what is on disk from what is served.
    tokio::spawn(async move { save_doc(&core, p, turn).await }).await.map_err(|e| RpcError::internal(e.to_string()))?
}

/// Served once it is on disk. The write waits for the disk, so it never holds
/// the state lock or the runtime thread: both carry every terminal's typing.
async fn save_doc(
    core: &Core,
    p: DocSetParams,
    _turn: tokio::sync::OwnedMutexGuard<()>,
) -> Result<DocSetResult, RpcError> {
    let name = p.name;
    let (current, mut docs) = {
        let st = core.lock();
        let current = st.docs.get(&name).map_or(0, |d| d.version);
        if p.version != current {
            return Err(RpcError::new(
                "conflict",
                format!("document {name:?} is at version {current}, not {}", p.version),
                "read doc.get and retry with its version",
            ));
        }
        (current, st.docs.clone())
    };
    let version = current.checked_add(1).ok_or_else(|| RpcError::internal("document version exhausted"))?;
    docs.insert(name.clone(), DocGetResult { value: p.value, version });
    let bytes = serde_json::to_vec(&docs).expect("documents serialize");
    let path = core.paths.state.join("docs.json");
    blocking(move || write_atomic(&path, &bytes).map_err(|e| RpcError::internal(format!("cannot save document: {e}"))))
        .await?;
    let mut st = core.lock();
    st.docs = docs;
    core.doc_event(&mut st, &name, json!({"name": name, "version": version}), None);
    Ok(DocSetResult { version })
}
