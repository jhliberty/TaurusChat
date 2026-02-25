import type { UserData, MessageData, ConnectionStatus } from './types';
import * as client from './client';

/** Reactive SpacetimeDB state using Svelte 5 runes */
class SpacetimeStore {
  status = $state<ConnectionStatus>('disconnected');
  identity = $state<string | null>(null);
  users = $state<UserData[]>([]);
  messages = $state<MessageData[]>([]);
  error = $state<string | null>(null);

  private pollInterval: ReturnType<typeof setInterval> | null = null;

  /** Connect to SpacetimeDB */
  async connect(host: string = 'http://127.0.0.1:3000', dbName: string = 'taurus') {
    if (this.status === 'connected' || this.status === 'connecting') {
      return;
    }

    this.status = 'connecting';
    this.error = null;

    try {
      const identity = await client.connect(host, dbName);
      this.identity = identity;
      this.status = 'connected';
      
      // Start polling for updates
      this.startPolling();
      
      // Initial data fetch
      await this.refresh();
    } catch (e) {
      this.status = 'error';
      this.error = e instanceof Error ? e.message : String(e);
      throw e;
    }
  }

  /** Disconnect from SpacetimeDB */
  async disconnect() {
    this.stopPolling();
    
    try {
      await client.disconnect();
    } finally {
      this.status = 'disconnected';
      this.identity = null;
      this.users = [];
      this.messages = [];
    }
  }

  /** Refresh data from cache */
  async refresh() {
    if (this.status !== 'connected') return;

    try {
      const [users, messages] = await Promise.all([
        client.getUsers(),
        client.getMessages()
      ]);
      
      this.users = users;
      this.messages = messages.sort((a, b) => a.sent_at - b.sent_at);
    } catch (e) {
      console.error('Failed to refresh data:', e);
    }
  }

  /** Set current user's display name */
  async setName(name: string) {
    await client.setName(name);
    // Data will be updated on next poll
  }

  /** Send a chat message */
  async sendMessage(content: string) {
    if (!content.trim()) return;
    await client.sendMessage(content);
    // Message will appear on next poll
  }

  /** Get display name for an identity */
  getDisplayName(identity: string): string {
    const user = this.users.find(u => u.identity === identity);
    return user?.name || identity.slice(0, 8) + '...';
  }

  /** Check if identity is current user */
  isCurrentUser(identity: string): boolean {
    return this.identity === identity;
  }

  private startPolling(intervalMs: number = 500) {
    this.stopPolling();
    this.pollInterval = setInterval(() => this.refresh(), intervalMs);
  }

  private stopPolling() {
    if (this.pollInterval) {
      clearInterval(this.pollInterval);
      this.pollInterval = null;
    }
  }
}

/** Global SpacetimeDB store instance */
export const spacetime = new SpacetimeStore();
