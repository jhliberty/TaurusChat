/** User data from SpacetimeDB */
export interface UserData {
  identity: string;
  name: string | null;
  online: boolean;
}

/** Message data from SpacetimeDB */
export interface MessageData {
  id: number;
  sender: string;
  content: string;
  sent_at: number;
}

/** Connection status */
export type ConnectionStatus = 'disconnected' | 'connecting' | 'connected' | 'error';
