import "./styles.css";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { Toaster, TooltipProvider } from "@zonsh/ui";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./app";
import { Boundary } from "./boundary";
import { Gate } from "./gate";
import { LookProvider } from "./look";

const queryClient = new QueryClient({
  defaultOptions: {
    // Data is local and pushed over SSE, so no refetch-on-focus churn.
    queries: { staleTime: 30_000, refetchOnWindowFocus: false, retry: 1 },
  },
});

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <LookProvider>
      <QueryClientProvider client={queryClient}>
        <TooltipProvider>
          <Boundary
            fallback={(e, retry) => (
              <div role="alert" style={{ padding: 40, fontFamily: "system-ui" }}>
                <p>zack hit an error: {e.message}</p>
                <button type="button" onClick={retry}>
                  Try again
                </button>{" "}
                <button type="button" onClick={() => location.reload()}>
                  Reload
                </button>
              </div>
            )}
          >
            <Gate>
              <App />
            </Gate>
          </Boundary>
          <Toaster />
        </TooltipProvider>
      </QueryClientProvider>
    </LookProvider>
  </StrictMode>,
);
