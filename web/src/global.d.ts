export {};

declare global {
  interface NumeraBridgePayload {
    endpoint: string;
    token: string;
  }

  interface Window {
    __NUMERA_UPDATES__?: NumeraBridgePayload;
    numeraError?: (message: string) => void;
  }
}
