import { Component, type ReactNode } from "react";

/**
 * Catches a crash in one part of the UI so the rest keeps working. `fallback` gets the error and
 * a retry; `retries` remounts the children automatically first (useful for mount-order races in
 * third-party editors).
 */
export class Boundary extends Component<
  { children: ReactNode; fallback: (error: Error, retry: () => void) => ReactNode; retries?: number },
  { error: Error | null; attempt: number }
> {
  state = { error: null as Error | null, attempt: 0 };

  static getDerivedStateFromError(error: Error) {
    return { error };
  }

  componentDidCatch(error: Error) {
    console.warn("[zack] recovered from a UI error:", error.message);
    if (this.state.attempt < (this.props.retries ?? 0)) {
      queueMicrotask(() => this.setState((s) => ({ error: null, attempt: s.attempt + 1 })));
    }
  }

  retry = () => this.setState((s) => ({ error: null, attempt: s.attempt + 1 }));

  render() {
    const { error, attempt } = this.state;
    if (error && attempt >= (this.props.retries ?? 0)) return this.props.fallback(error, this.retry);
    if (error) return null;
    return <div key={attempt} className="contents">{this.props.children}</div>;
  }
}
