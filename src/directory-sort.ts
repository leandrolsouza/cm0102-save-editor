export function directorySortHeading(
  label: string,
  action: string,
  target: string,
  order: "ascending" | "descending" | undefined,
  numeric = false,
): string {
  return `<th scope="col"${numeric ? ' class="number"' : ""}${order ? ` aria-sort="${order}"` : ""}>
    <button class="directory-sort" type="button" ${target} aria-label="${action}" title="${action}">
      ${label} <span aria-hidden="true">${order === "ascending" ? "↑" : order === "descending" ? "↓" : "↕"}</span>
    </button></th>`;
}
