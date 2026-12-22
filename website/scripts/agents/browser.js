(() => {
  const context = document.modelContext ?? navigator.modelContext;
  if (!context?.registerTool) return;
  const tools = TOOL_DEFINITIONS;
  for (const tool of tools) {
    context.registerTool({
      ...tool,
      async execute(args) {
        const response = await fetch("/mcp", {
          method: "POST",
          headers: {
            "Content-Type": "application/json",
            Accept: "application/json, text/event-stream",
          },
          credentials: "omit",
          body: JSON.stringify({
            jsonrpc: "2.0",
            id: 1,
            method: "tools/call",
            params: { name: tool.name, arguments: args },
          }),
        });
        const reply = await response.json();
        if (!reply.result)
          throw new Error(reply.error?.message ?? "Cannot read public data");
        return reply.result;
      },
    });
  }
  const search = tools.find((t) => t.name.startsWith("search_"));
  context.registerTool({
    name: "show_results_on_page",
    description:
      "Show a dismissible list of public search results in the current tab when the user asks to see them.",
    inputSchema: search.inputSchema,
    async execute(args) {
      const res = await fetch("/mcp", {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          Accept: "application/json, text/event-stream",
        },
        credentials: "omit",
        body: JSON.stringify({
          jsonrpc: "2.0",
          id: 1,
          method: "tools/call",
          params: { name: search.name, arguments: args },
        }),
      });
      const reply = await res.json();
      if (!reply.result?.structuredContent) throw Error("Cannot read results");
      document.querySelector("dialog[data-agent-results]")?.close();
      const dialog = document.createElement("dialog");
      dialog.dataset.agentResults = "";
      dialog.setAttribute("aria-label", "Search results");
      dialog.style.cssText =
        "margin:auto;padding:1.5rem;max-width:min(90vw,38rem);max-height:80vh;overflow:auto;background:white;color:#151515;border:1px solid #999;border-radius:12px";
      const close = document.createElement("button");
      close.textContent = "Close results";
      close.style.cssText = "cursor:pointer;text-decoration:underline";
      close.onclick = () => dialog.close();
      dialog.onclose = () => dialog.remove();
      const list = document.createElement("ol");
      const results = reply.result.structuredContent.results;
      if (!results.length) list.textContent = "No matching pages.";
      for (const item of results) {
        const li = document.createElement("li");
        const link = document.createElement("a");
        const href = new URL(item.url || item.link || item.eventLink);
        if (href.protocol !== "https:") continue;
        link.href = href.href;
        link.textContent = item.title || item.name;
        link.style.cssText =
          "display:block;color:#1647a0;text-decoration:underline;padding:.5rem 0";
        li.append(link);
        list.append(li);
      }
      dialog.append(close, list);
      document.body.append(dialog);
      dialog.showModal();
      return reply.result;
    },
  });
})();
