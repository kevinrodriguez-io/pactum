import React from "react";
import Link from "next/link";
import { unified } from "unified";
import remarkParse from "remark-parse";
import remarkGfm from "remark-gfm";
import type {
  Blockquote,
  Code,
  Heading,
  Link as MdLink,
  List,
  ListItem,
  Paragraph,
  PhrasingContent,
  Root,
  RootContent,
  Table,
  TableCell,
  TableRow,
} from "mdast";
import { highlightCode } from "./shiki";
import { slugifyHeading, type TocItem } from "./docs";
import { CodeBlock } from "@/components/code-block";

function extractPlainText(nodes: PhrasingContent[]): string {
  return nodes
    .map((node) => {
      if (node.type === "text" || node.type === "inlineCode") {
        return node.value;
      }
      if ("children" in node && Array.isArray(node.children)) {
        return extractPlainText(node.children as PhrasingContent[]);
      }
      return "";
    })
    .join("");
}

function collectCodeNodes(node: Root | RootContent, out: Code[]): void {
  if (node.type === "code") {
    out.push(node);
    return;
  }
  if ("children" in node && Array.isArray(node.children)) {
    for (const child of node.children) {
      collectCodeNodes(child as RootContent, out);
    }
  }
}

function renderInline(
  nodes: PhrasingContent[],
  keyPrefix: string
): React.ReactNode[] {
  return nodes.map((node, index) => {
    const key = `${keyPrefix}-${index}`;
    switch (node.type) {
      case "text":
        return <React.Fragment key={key}>{node.value}</React.Fragment>;
      case "inlineCode":
        return (
          <code
            key={key}
            className="rounded-[5px] border border-[var(--border)] bg-[var(--well)] px-1.5 py-0.5 font-mono text-[0.84em] text-[var(--ink)]"
          >
            {node.value}
          </code>
        );
      case "strong":
        return (
          <strong key={key} className="font-semibold text-[var(--ink)]">
            {renderInline(node.children, key)}
          </strong>
        );
      case "emphasis":
        return (
          <em key={key} className="italic">
            {renderInline(node.children, key)}
          </em>
        );
      case "delete":
        return (
          <del key={key} className="text-[var(--muted)] line-through">
            {renderInline(node.children, key)}
          </del>
        );
      case "break":
        return <br key={key} />;
      case "link": {
        const linkNode = node as MdLink;
        const href = linkNode.url;
        const isInternal = href.startsWith("/") || href.startsWith("#");
        const isRawFile =
          href.endsWith(".md") ||
          href.endsWith(".txt") ||
          href.endsWith(".json");
        const className =
          "font-medium text-[var(--ink)] underline decoration-[var(--border-strong)] underline-offset-[3px] transition-colors duration-150 hover:text-[var(--accent)] hover:decoration-[var(--accent)]";

        if (isInternal && !isRawFile) {
          return (
            <Link key={key} href={href} className={className}>
              {renderInline(linkNode.children, key)}
            </Link>
          );
        }
        return (
          <a
            key={key}
            href={href}
            className={className}
            target={isInternal ? undefined : "_blank"}
            rel={isInternal ? undefined : "noopener noreferrer"}
          >
            {renderInline(linkNode.children, key)}
          </a>
        );
      }
      default:
        return null;
    }
  });
}

function isCalloutBlockquote(node: Blockquote): boolean {
  const first = node.children[0];
  if (!first || first.type !== "paragraph") return false;
  const firstChild = first.children[0];
  return firstChild?.type === "strong";
}

export async function renderMarkdown(markdown: string): Promise<{
  content: React.ReactNode;
  headings: TocItem[];
}> {
  const tree = unified().use(remarkParse).use(remarkGfm).parse(markdown) as Root;

  const codeNodes: Code[] = [];
  collectCodeNodes(tree, codeNodes);

  const highlightedMap = new Map<Code, string>();
  await Promise.all(
    codeNodes.map(async (codeNode) => {
      const html = await highlightCode(codeNode.value, codeNode.lang ?? "text");
      highlightedMap.set(codeNode, html);
    })
  );

  const headings: TocItem[] = [];
  const slugCounts = new Map<string, number>();

  function renderBlock(node: RootContent, index: number, prefix: string): React.ReactNode {
    const key = `${prefix}-${index}`;

    switch (node.type) {
      case "heading": {
        const h = node as Heading;
        const plain = extractPlainText(h.children).trim();
        const base = slugifyHeading(plain) || "section";
        const seen = slugCounts.get(base) ?? 0;
        slugCounts.set(base, seen + 1);
        const id = seen === 0 ? base : `${base}-${seen}`;

        if (h.depth === 2 || h.depth === 3) {
          headings.push({ id, text: plain, level: h.depth });
        }

        const inner = (
          <>
            <span>{renderInline(h.children, key)}</span>
            <a
              href={`#${id}`}
              aria-label={`Link to ${plain}`}
              className="ml-2 inline-block font-mono text-[0.75em] font-normal text-[var(--muted)] opacity-0 transition-opacity duration-150 group-hover:opacity-100 focus:opacity-100 hover:text-[var(--accent)]"
            >
              #
            </a>
          </>
        );

        if (h.depth === 1) {
          return (
            <h1
              key={key}
              id={id}
              className="group scroll-mt-24 text-3xl font-semibold tracking-[-0.035em] text-[var(--ink)] [text-wrap:balance]"
            >
              {inner}
            </h1>
          );
        }
        if (h.depth === 2) {
          return (
            <h2
              key={key}
              id={id}
              className="group mt-12 mb-4 scroll-mt-24 border-t border-[var(--border)] pt-8 text-[1.375rem] font-semibold tracking-[-0.025em] text-[var(--ink)] [text-wrap:balance] first:mt-0 first:border-t-0 first:pt-0"
            >
              {inner}
            </h2>
          );
        }
        if (h.depth === 3) {
          return (
            <h3
              key={key}
              id={id}
              className="group mt-8 mb-3 scroll-mt-24 text-[1.0625rem] font-semibold tracking-[-0.015em] text-[var(--ink)] [text-wrap:balance]"
            >
              {inner}
            </h3>
          );
        }
        return (
          <h4
            key={key}
            id={id}
            className="group mt-6 mb-2 scroll-mt-24 text-sm font-semibold text-[var(--ink)]"
          >
            {inner}
          </h4>
        );
      }

      case "paragraph": {
        const p = node as Paragraph;
        return (
          <p
            key={key}
            className="my-4 text-[15px] leading-[1.7] text-[var(--ink-secondary)] [text-wrap:pretty]"
          >
            {renderInline(p.children, key)}
          </p>
        );
      }

      case "code": {
        const c = node as Code;
        const html = highlightedMap.get(c) ?? "";
        return (
          <div key={key} className="my-5">
            <CodeBlock
              code={c.value}
              html={html}
              lang={c.lang ?? "text"}
              title={c.meta ?? undefined}
            />
          </div>
        );
      }

      case "list": {
        const list = node as List;
        const Tag = list.ordered ? "ol" : "ul";
        return (
          <Tag
            key={key}
            className={`my-4 space-y-2 pl-5 text-[15px] leading-[1.68] text-[var(--ink-secondary)] ${
              list.ordered ? "list-decimal marker:font-mono marker:text-xs marker:text-[var(--muted)]" : "list-disc marker:text-[var(--muted)]"
            }`}
          >
            {list.children.map((item: ListItem, itemIdx: number) => (
              <li key={`${key}-li-${itemIdx}`} className="pl-1 [text-wrap:pretty]">
                {item.children.map((child, childIdx) => {
                  if (child.type === "paragraph" && item.children.length === 1) {
                    return (
                      <React.Fragment key={`${key}-li-${itemIdx}-p-${childIdx}`}>
                        {renderInline(child.children, `${key}-li-${itemIdx}-p-${childIdx}`)}
                      </React.Fragment>
                    );
                  }
                  return renderBlock(child, childIdx, `${key}-li-${itemIdx}`);
                })}
              </li>
            ))}
          </Tag>
        );
      }

      case "blockquote": {
        const bq = node as Blockquote;
        const callout = isCalloutBlockquote(bq);
        return (
          <blockquote
            key={key}
            className={
              callout
                ? "my-6 rounded-[12px] border border-[var(--border)] border-l-2 border-l-[var(--accent)] bg-[var(--well)] px-4 py-3.5 text-[14.5px] leading-[1.65] text-[var(--ink-secondary)] [&>p]:my-0"
                : "my-6 border-l-2 border-[var(--border-strong)] pl-4 text-[15px] leading-[1.68] text-[var(--ink-secondary)] [&>p]:my-0"
            }
          >
            {bq.children.map((child, idx) => renderBlock(child, idx, key))}
          </blockquote>
        );
      }

      case "table": {
        const table = node as Table;
        const [headerRow, ...bodyRows] = table.children;
        return (
          <div
            key={key}
            className="my-6 overflow-x-auto rounded-[12px] bg-[var(--surface)] shadow-[var(--shadow-card)]"
          >
            <table className="w-full border-collapse text-left text-[13.5px] [font-variant-numeric:tabular-nums]">
              {headerRow && (
                <thead>
                  <tr className="border-b border-[var(--border)] bg-[var(--well)]">
                    {headerRow.children.map((cell: TableCell, cellIdx: number) => (
                      <th
                        key={`${key}-th-${cellIdx}`}
                        className="px-3.5 py-2.5 font-medium text-[var(--ink)] whitespace-nowrap"
                      >
                        {renderInline(cell.children, `${key}-th-${cellIdx}`)}
                      </th>
                    ))}
                  </tr>
                </thead>
              )}
              <tbody className="divide-y divide-[var(--border)]">
                {bodyRows.map((row: TableRow, rowIdx: number) => (
                  <tr
                    key={`${key}-tr-${rowIdx}`}
                    className="transition-colors duration-150 hover:bg-[var(--well)]/60"
                  >
                    {row.children.map((cell: TableCell, cellIdx: number) => (
                      <td
                        key={`${key}-td-${rowIdx}-${cellIdx}`}
                        className="px-3.5 py-2.5 align-top text-[var(--ink-secondary)]"
                      >
                        {renderInline(
                          cell.children,
                          `${key}-td-${rowIdx}-${cellIdx}`
                        )}
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        );
      }

      case "thematicBreak":
        return <hr key={key} className="my-10 border-[var(--border)]" />;

      default:
        return null;
    }
  }

  const content = (
    <div className="pactum-prose">
      {tree.children.map((node, i) => renderBlock(node, i, "root"))}
    </div>
  );

  return { content, headings };
}
