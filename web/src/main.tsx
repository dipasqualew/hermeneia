import { createTheme, ThemeProvider } from "@mui/material/styles";
import { createRoot } from "react-dom/client";
import { App } from "./App.tsx";

const theme = createTheme({
  palette: {
    primary: { main: "#106955" },
    background: { default: "#f6f7f5" },
    text: { primary: "#202f2d", secondary: "#5c6b68" },
  },
  shape: { borderRadius: 9 },
  typography: {
    fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif',
    button: { textTransform: "none", fontWeight: 550 },
  },
  components: {
    MuiButton: { defaultProps: { disableElevation: true } },
  },
});

createRoot(document.getElementById("root")!).render(
  <ThemeProvider theme={theme}>
    <App />
  </ThemeProvider>,
);
