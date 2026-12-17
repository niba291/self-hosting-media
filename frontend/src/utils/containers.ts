import type { LibraryContainer } from "@/utils/api";

export interface ContainerRow {
  id: number;
  title: string;
  depth: number;
  ancestorHidden: boolean;
}

export function buildContainerRows(containers: LibraryContainer[], excludedIds: number[]): ContainerRow[] {
  const excluded = new Set(excludedIds);
  const nodes = new Map<
    number,
    { id: number; title: string; parentId: number | null; children: number[] }
  >();
  for (const container of containers) {
    nodes.set(container.id, {
      id: container.id,
      title: container.title,
      parentId: container.parentId,
      children: [],
    });
  }

  const roots: number[] = [];
  for (const container of containers) {
    const parentId = container.parentId;
    if (parentId !== null && parentId !== container.id && nodes.has(parentId)) {
      nodes.get(parentId)?.children.push(container.id);
    } else {
      roots.push(container.id);
    }
  }

  const sortIds = (ids: number[]) => {
    ids.sort((leftId, rightId) => {
      const left = nodes.get(leftId);
      const right = nodes.get(rightId);
      if (!left || !right) {
        return leftId - rightId;
      }
      const byTitle = left.title.localeCompare(right.title, "es", { sensitivity: "base" });
      return byTitle !== 0 ? byTitle : left.id - right.id;
    });
  };

  sortIds(roots);
  for (const node of nodes.values()) {
    sortIds(node.children);
  }

  const rows: ContainerRow[] = [];
  const visited = new Set<number>();
  const visit = (id: number, depth: number, ancestorHidden: boolean) => {
    if (visited.has(id)) {
      return;
    }
    visited.add(id);
    const node = nodes.get(id);
    if (!node) {
      return;
    }
    rows.push({ id: node.id, title: node.title, depth, ancestorHidden });
    const hideChildren = ancestorHidden || excluded.has(id);
    for (const childId of node.children) {
      visit(childId, depth + 1, hideChildren);
    }
  };

  for (const id of roots) {
    visit(id, 0, false);
  }
  for (const id of nodes.keys()) {
    visit(id, 0, false);
  }

  return rows;
}
