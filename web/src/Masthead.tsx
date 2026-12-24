import type { ReactNode } from "react";
import { Icon } from "./Icon.tsx";

/** The bar above every page but the workbench. */
export function Masthead({ title, children }: { title?: ReactNode; children?: ReactNode }) {
  return (
    <header className="masthead">
      <a className="home" href="#/" aria-label={title ? "Back to the library" : "Hermeneia"}>
        <Icon name={title ? "back" : "book"} />
        <span>{title ? "Library" : "Hermeneia"}</span>
      </a>
      {title && <div className="running-title">{title}</div>}
      <nav>{children}</nav>
    </header>
  );
}
