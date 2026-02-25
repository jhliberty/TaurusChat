<script lang="ts">
  import { spacetime } from '$lib/spacetimedb';
  import { Button, Input, Badge, Avatar, Spinner, Alert, Tooltip } from 'flowbite-svelte';
  import { PaperPlaneSolid, UserCircleSolid, ArrowRightToBracketOutline, CloseOutline, SunSolid, MoonSolid } from 'flowbite-svelte-icons';

  let messageInput = $state('');
  let nameInput = $state('');
  let showNameForm = $state(false);
  let messagesContainer: HTMLDivElement;
  let darkMode = $state(
    typeof window !== 'undefined' 
      ? window.matchMedia('(prefers-color-scheme: dark)').matches 
      : false
  );

  // Sync dark mode class with state
  $effect(() => {
    if (typeof document !== 'undefined') {
      if (darkMode) {
        document.documentElement.classList.add('dark');
      } else {
        document.documentElement.classList.remove('dark');
      }
    }
  });

  function toggleDarkMode() {
    darkMode = !darkMode;
  }

  // Auto-scroll to bottom when messages change
  $effect(() => {
    if (spacetime.messages.length && messagesContainer) {
      messagesContainer.scrollTop = messagesContainer.scrollHeight;
    }
  });

  async function handleConnect() {
    try {
      await spacetime.connect();
    } catch (e) {
      console.error('Connection failed:', e);
    }
  }

  async function handleDisconnect() {
    await spacetime.disconnect();
  }

  async function handleSendMessage(e: Event) {
    e.preventDefault();
    if (!messageInput.trim()) return;
    
    try {
      await spacetime.sendMessage(messageInput);
      messageInput = '';
    } catch (e) {
      console.error('Failed to send message:', e);
    }
  }

  async function handleSetName(e: Event) {
    e.preventDefault();
    if (!nameInput.trim()) return;
    
    try {
      await spacetime.setName(nameInput);
      nameInput = '';
      showNameForm = false;
    } catch (e) {
      console.error('Failed to set name:', e);
    }
  }

  function formatTime(microseconds: number): string {
    const date = new Date(microseconds / 1000);
    return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }

  function getInitials(name: string): string {
    return name.slice(0, 2).toUpperCase();
  }
</script>

<div class="h-screen flex flex-col bg-gray-100 dark:bg-gray-900">
  <!-- Header -->
  <header class="bg-white dark:bg-gray-800 border-b border-gray-200 dark:border-gray-700 px-6 py-3">
    <div class="flex items-center justify-between">
      <div class="flex items-center gap-3">
        <div class="w-10 h-10 rounded-xl bg-gradient-to-br from-indigo-500 to-purple-600 flex items-center justify-center">
          <span class="text-white font-bold text-lg">T</span>
        </div>
        <div>
          <h1 class="text-lg font-semibold text-gray-900 dark:text-white">Taurus</h1>
          <p class="text-xs text-gray-500 dark:text-gray-400">SpacetimeDB Chat</p>
        </div>
      </div>
      
      <div class="flex items-center gap-2">
        <Button size="xs" color="light" onclick={toggleDarkMode}>
          {#if darkMode}
            <SunSolid class="w-4 h-4" />
          {:else}
            <MoonSolid class="w-4 h-4" />
          {/if}
        </Button>
        {#if spacetime.status === 'connected'}
          <div class="relative">
            <Button size="xs" color="light" onclick={() => showNameForm = !showNameForm}>
              <UserCircleSolid class="w-4 h-4" />
            </Button>
            <span class="absolute -bottom-0.5 -right-0.5 w-2.5 h-2.5 bg-green-500 rounded-full border-2 border-white dark:border-gray-800"></span>
          </div>
          <Tooltip>Set display name</Tooltip>
          <Button size="xs" color="light" onclick={handleDisconnect}>
            <CloseOutline class="w-4 h-4" />
          </Button>
          <Tooltip>Disconnect</Tooltip>
        {:else if spacetime.status === 'connecting'}
          <Spinner size="5" />
          <span class="text-sm text-gray-500">Connecting...</span>
        {:else}
          <Badge color="gray" class="px-3">● Offline</Badge>
          <Button size="sm" color="primary" onclick={handleConnect}>
            <ArrowRightToBracketOutline class="w-4 h-4 mr-2" />
            Connect
          </Button>
        {/if}
      </div>
    </div>
    
    {#if showNameForm && spacetime.status === 'connected'}
      <form class="mt-3 flex gap-2 max-w-md mx-auto" onsubmit={handleSetName}>
        <Input size="sm" bind:value={nameInput} placeholder="Enter display name..." class="flex-1" />
        <Button size="sm" type="submit">Save</Button>
        <Button size="sm" color="alternative" onclick={() => showNameForm = false}>Cancel</Button>
      </form>
    {/if}
  </header>

  {#if spacetime.error}
    <Alert color="red" class="mx-6 mt-4">{spacetime.error}</Alert>
  {/if}

  {#if spacetime.status === 'connected'}
    <div class="flex-1 flex overflow-hidden w-full">
      <!-- Sidebar -->
      <aside class="w-64 bg-white dark:bg-gray-800 border-r border-gray-200 dark:border-gray-700 flex flex-col">
        <div class="p-4 border-b border-gray-200 dark:border-gray-700">
          <h2 class="text-sm font-semibold text-gray-500 dark:text-gray-400 uppercase tracking-wider">Users ({spacetime.users.length})</h2>
        </div>
        <div class="flex-1 overflow-y-auto p-2">
          {#each spacetime.users as user}
            <div class="flex items-center gap-3 p-2 rounded-lg hover:bg-gray-50 dark:hover:bg-gray-700/50 transition-colors">
              <div class="relative">
                <Avatar size="sm">{getInitials(user.name || user.identity)}</Avatar>
                <span class="absolute bottom-0 right-0 w-3 h-3 rounded-full border-2 border-white dark:border-gray-800 {user.online ? 'bg-green-500' : 'bg-gray-400'}"></span>
              </div>
              <div class="flex-1 min-w-0">
                <p class="text-sm font-medium text-gray-900 dark:text-white truncate">
                  {user.name || user.identity.slice(0, 8) + '...'}
                </p>
                {#if spacetime.isCurrentUser(user.identity)}
                  <p class="text-xs text-indigo-600 dark:text-indigo-400">You</p>
                {:else}
                  <p class="text-xs text-gray-500">{user.online ? 'Online' : 'Offline'}</p>
                {/if}
              </div>
            </div>
          {:else}
            <p class="text-sm text-gray-500 p-4 text-center">No users yet</p>
          {/each}
        </div>
      </aside>

      <!-- Chat area -->
      <main class="flex-1 flex flex-col bg-gray-50 dark:bg-gray-900">
        <!-- Messages -->
        <div bind:this={messagesContainer} class="flex-1 overflow-y-auto p-4 space-y-4">
          {#each spacetime.messages as message}
            {@const isOwn = spacetime.isCurrentUser(message.sender)}
            <div class="flex {isOwn ? 'justify-end' : 'justify-start'}">
              <div class="flex gap-2 max-w-[70%] {isOwn ? 'flex-row-reverse' : ''}">
                {#if !isOwn}
                  <Avatar size="sm">{getInitials(spacetime.getDisplayName(message.sender))}</Avatar>
                {/if}
                <div>
                  <div class="flex items-center gap-2 mb-1 {isOwn ? 'justify-end' : ''}">
                    <span class="text-xs font-medium text-gray-600 dark:text-gray-400">
                      {spacetime.getDisplayName(message.sender)}
                    </span>
                    <span class="text-xs text-gray-400">
                      {formatTime(message.sent_at)}
                    </span>
                  </div>
                  <div class="px-4 py-2.5 rounded-2xl {isOwn 
                    ? 'bg-indigo-600 text-white rounded-br-md' 
                    : 'bg-white dark:bg-gray-800 text-gray-900 dark:text-white rounded-bl-md shadow-sm'}">
                    {message.content}
                  </div>
                </div>
              </div>
            </div>
          {:else}
            <div class="flex-1 flex items-center justify-center h-full">
              <div class="text-center">
                <div class="w-16 h-16 rounded-full bg-gray-200 dark:bg-gray-700 flex items-center justify-center mx-auto mb-4">
                  <PaperPlaneSolid class="w-8 h-8 text-gray-400" />
                </div>
                <p class="text-gray-500 dark:text-gray-400">No messages yet</p>
                <p class="text-sm text-gray-400">Send a message to start the conversation</p>
              </div>
            </div>
          {/each}
        </div>

        <!-- Message input -->
        <div class="p-4 bg-white dark:bg-gray-800 border-t border-gray-200 dark:border-gray-700">
          <form class="flex gap-3" onsubmit={handleSendMessage}>
            <Input 
              bind:value={messageInput} 
              placeholder="Type a message..." 
              class="flex-1"
            />
            <Button type="submit" disabled={!messageInput.trim()} color="primary" class="px-4">
              <PaperPlaneSolid class="w-5 h-5" />
            </Button>
          </form>
        </div>
      </main>
    </div>
  {:else}
    <!-- Welcome screen -->
    <div class="flex-1 flex items-center justify-center">
      <div class="text-center max-w-md px-6">
        <div class="w-20 h-20 rounded-2xl bg-gradient-to-br from-indigo-500 to-purple-600 flex items-center justify-center mx-auto mb-6">
          <span class="text-white font-bold text-3xl">T</span>
        </div>
        <h2 class="text-2xl font-bold text-gray-900 dark:text-white mb-2">Welcome to Taurus</h2>
        <p class="text-gray-500 dark:text-gray-400 mb-8">Real-time chat powered by SpacetimeDB. Connect to start messaging.</p>
        {#if spacetime.status === 'connecting'}
          <Spinner size="10" />
        {:else}
          <Button size="lg" onclick={handleConnect}>
            <ArrowRightToBracketOutline class="w-5 h-5 mr-2" />
            Connect to SpacetimeDB
          </Button>
        {/if}
      </div>
    </div>
  {/if}
</div>
