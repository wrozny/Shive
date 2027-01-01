# Design

- **What was told** is kept by the server as hashes of the texts. Each conversation has its own process, so nothing has to be stored or cleaned up, and a changed note or digest counts as new by itself. Rejected: a parameter such as `context: false`, which costs tokens in every call and leaves the decision to the agent.
- **Lost context.** The server cannot see that a client has shortened a conversation. That is why an explicit `brief` never leaves anything out.
- **Agents of an agent** share its server. One that only gets a number of a task does not hear the notes again and has to call `brief`.
- **Digest in short** is its first 800 characters, cut at the end of a line. Rejected: only the first line, which has no pitfalls.
