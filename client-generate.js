import {
  //AnchorIdl,
  rootNodeFromAnchorWithoutDefaultVisitor,
} from "@codama/nodes-from-anchor";
import { renderJavaScriptVisitor, renderRustVisitor } from "@codama/renderers";
import { visit } from "@codama/visitors-core";
import anchorIdl from "./target/idl/dudes4sale.json" with { type: "json" };

async function generateClients() {
  const node = rootNodeFromAnchorWithoutDefaultVisitor(anchorIdl);

  const clients = [
    {
      type: "JS",
      dir: "clients/generated/js/src",
      renderVisitor: renderJavaScriptVisitor,
    },
    {
      type: "Rust",
      dir: "clients/generated/rust/src",
      renderVisitor: renderRustVisitor,
    },
  ];

  for (const client of clients) {
    try {
      await visit(node, await client.renderVisitor(client.dir));
      console.log(
        `✅ Successfully generated ${client.type} client for directory: ${client.dir}!`
      );
    } catch (e) {
      console.error(`Error in ${client.renderVisitor.name}:`, e);
      throw e;
    }
  }
}

generateClients();
