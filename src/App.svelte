<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { ShieldCheck, KeyRound, LayoutDashboard, Shield, Settings, Search, Plus, LockKeyhole, Copy, Eye, EyeOff, Trash2, Download, Upload, LogOut, RefreshCw, X, Globe, AlertTriangle, CheckCircle2, Menu } from 'lucide-svelte';
  import { onMount } from 'svelte';

  type Entry = { id: string; title: string; username: string; password: string; url: string; notes: string; category: string; createdAt: number; updatedAt: number };
  let exists = false, unlocked = false, loading = true, busy = false;
  let password = '', confirmPassword = '', error = '', notice = '';
  let newMasterPassword = '', confirmNewMasterPassword = '', masterChangeMessage = '';
  let entries: Entry[] = [], selected = '', query = '', section = 'All items', showPassword = false;
  let modal = false, editing = false;
  let form: Entry = blankEntry();
  let autoLockMinutes = 5, timer: ReturnType<typeof setTimeout>;
  let csvInput: HTMLInputElement;

  function blankEntry(): Entry { return { id: crypto.randomUUID(), title: '', username: '', password: '', url: '', notes: '', category: 'Personal', createdAt: 0, updatedAt: 0 }; }
  $: filtered = entries.filter(e => `${e.title} ${e.username} ${e.url} ${e.category} ${e.notes}`.toLowerCase().includes(query.toLowerCase()));
  $: current = entries.find(e => e.id === selected) ?? filtered[0] ?? null;
  $: security = (() => {
    const passwords = entries.map(e => e.password).filter(Boolean);
    const counts = new Map<string, number>(); passwords.forEach(p => counts.set(p, (counts.get(p) ?? 0) + 1));
    const reused = [...counts.values()].filter(n => n > 1).reduce((a, n) => a + n, 0);
    const weak = passwords.filter(p => p.length < 12 || /^(password|123456|qwerty|letmein)/i.test(p)).length;
    return { reused, weak, total: entries.length, score: entries.length ? Math.max(0, Math.round(100 - (weak * 20) - (reused * 15))) : 100 };
  })();

  onMount(async () => { try { exists = await invoke<boolean>('vault_exists'); } catch (e) { error = String(e); } finally { loading = false; } });
  function touch() { if (!unlocked) return; clearTimeout(timer); timer = setTimeout(() => { void lock(); }, autoLockMinutes * 60_000); }
  async function createOrUnlock() {
    error = ''; busy = true;
    try {
      if (!exists) {
        if (password.length < 12) throw new Error('Use a master password with at least 12 characters.');
        if (password !== confirmPassword) throw new Error('The master passwords do not match.');
        await invoke('create_vault', { password }); exists = true;
      } else await invoke('unlock_vault', { password });
      password = ''; confirmPassword = ''; unlocked = true; await refresh(); touch();
    } catch (e) { error = String(e); } finally { busy = false; }
  }
  async function refresh() { entries = await invoke<Entry[]>('list_entries'); if (!entries.some(e => e.id === selected)) selected = entries[0]?.id ?? ''; }
  async function lock() { clearTimeout(timer); try { await invoke('lock_vault'); } catch {} entries = []; selected = ''; query = ''; showPassword = false; unlocked = false; password = ''; notice = ''; }
  async function changeMasterPassword() {
    masterChangeMessage = '';
    if (newMasterPassword.length < 12) { masterChangeMessage = 'Use at least 12 characters.'; return; }
    if (newMasterPassword !== confirmNewMasterPassword) { masterChangeMessage = 'The new passwords do not match.'; return; }
    try { await invoke('change_master_password', { newPassword: newMasterPassword }); newMasterPassword = ''; confirmNewMasterPassword = ''; masterChangeMessage = 'Master password changed successfully.'; touch(); }
    catch (e) { masterChangeMessage = String(e); }
  }
  async function saveEntry() {
    if (!form.title.trim()) { error = 'Name is required.'; return; }
    busy = true; error = '';
    try { const saved = await invoke<Entry>('save_entry', { entry: form }); await refresh(); selected = saved.id; modal = false; notice = editing ? 'Entry updated.' : 'Entry saved to the encrypted vault.'; touch(); }
    catch (e) { error = String(e); } finally { busy = false; }
  }
  function openAdd() { form = blankEntry(); editing = false; error = ''; modal = true; }
  function openEdit(entry: Entry) { form = { ...entry }; editing = true; error = ''; modal = true; }
  async function removeEntry() { if (!current || !confirm(`Permanently delete “${current.title}”?`)) return; try { await invoke('delete_entry', { id: current.id }); await refresh(); notice = 'Entry deleted.'; } catch (e) { error = String(e); } touch(); }
  async function copyText(value: string) { try { await navigator.clipboard.writeText(value); notice = 'Copied. Clear your clipboard if you copied a password.'; touch(); } catch { error = 'Clipboard access was denied.'; } }
  function generatePassword() { const chars = 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$%^&*()-_=+'; const bytes = crypto.getRandomValues(new Uint8Array(24)); form = { ...form, password: [...bytes].map(b => chars[b % chars.length]).join('') }; }
  async function importCsv(event: Event) {
    const input = event.currentTarget as HTMLInputElement; const file = input.files?.[0]; if (!file) return;
    try { busy = true; const contents = await file.text(); const count = await invoke<number>('import_csv', { contents }); await refresh(); notice = `Imported ${count} entries. Verify them before relying on them.`; }
    catch (e) { error = String(e); } finally { busy = false; input.value = ''; touch(); }
  }
  async function exportCsv() {
    try { const csv = await invoke<string>('export_csv'); const url = URL.createObjectURL(new Blob([csv], { type: 'text/csv;charset=utf-8' })); const a = document.createElement('a'); a.href = url; a.download = 'klmwarden-export.csv'; a.click(); URL.revokeObjectURL(url); notice = 'Plaintext CSV exported. It is not encrypted; store it safely and delete it when finished.'; touch(); }
    catch (e) { error = String(e); }
  }
  function passwordGrade(p: string) { if (!p) return 'Empty'; if (p.length >= 16 && /[a-z]/.test(p) && /[A-Z]/.test(p) && /\d/.test(p) && /[^A-Za-z0-9]/.test(p)) return 'Strong'; if (p.length >= 12) return 'Fair'; return 'Weak'; }
</script>

<svelte:head><title>KLMWarden — Private password vault</title><meta name="description" content="Local encrypted password manager" /></svelte:head>
<svelte:window onkeydown={() => touch()} onpointerdown={() => touch()} />

{#if loading}
  <div class="auth-screen"><div class="auth-card"><div class="brand-mark"><ShieldCheck size={26}/></div><h1>KLMWarden</h1><p>Loading your local vault…</p></div></div>
{:else if !unlocked}
  <div class="auth-screen"><div class="auth-card"><div class="brand-mark"><ShieldCheck size={28}/></div><div class="eyebrow">PRIVATE · LOCAL · ENCRYPTED</div><h1>{exists ? 'Welcome back.' : 'Create your vault.'}</h1><p>{exists ? 'Enter your master password to unlock your encrypted vault.' : 'Choose a strong master password. It cannot be recovered if you forget it.'}</p>
    <form onsubmit={(e) => { e.preventDefault(); void createOrUnlock(); }}><label for="master-password">Master password</label><input id="master-password" type="password" bind:value={password} autocomplete={exists ? 'current-password' : 'new-password'} required autofocus placeholder="Enter master password" />
    {#if !exists}<label for="confirm-password">Confirm master password</label><input id="confirm-password" type="password" bind:value={confirmPassword} autocomplete="new-password" required placeholder="Re-enter master password"/><small>Use at least 12 characters. A longer unique passphrase is recommended.</small>{/if}
    {#if error}<div class="error"><AlertTriangle size={16}/>{error}</div>{/if}<button class="primary wide" type="submit" disabled={busy}>{#if busy}Please wait…{:else}<LockKeyhole size={17}/>{exists ? 'Unlock vault' : 'Create encrypted vault'}{/if}</button></form>
    <div class="auth-foot"><ShieldCheck size={15}/> Your vault is stored locally on this device. No account or cloud sync.</div></div></div>
{:else}
<div class="app-shell">
  <aside class="sidebar"><div class="brand"><div class="brand-mark"><ShieldCheck size={22}/></div><div><div class="brand-name">KLM<span>Warden</span></div><div class="brand-subtitle">PRIVATE VAULT</div></div></div>
    <div class="vault-switch"><div class="vault-icon"><LockKeyhole size={17}/></div><div class="vault-meta"><strong>Personal vault</strong><span>Encrypted · This device</span></div><span class="online-dot"></span></div>
    <div class="nav-label">WORKSPACE</div><nav><button class:active={section === 'Overview'} class="nav-item" onclick={() => section = 'Overview'}><LayoutDashboard size={17}/>Overview</button><button class:active={section === 'All items'} class="nav-item" onclick={() => section = 'All items'}><KeyRound size={17}/>All items <span class="nav-count">{entries.length}</span></button><button class:active={section === 'Security'} class="nav-item" onclick={() => section = 'Security'}><Shield size={17}/>Security</button><button class:active={section === 'Settings'} class="nav-item" onclick={() => section = 'Settings'}><Settings size={17}/>Settings</button></nav>
    <div class="nav-label collection-label">COLLECTIONS</div>{#each ['Personal','Work','Email','Developer','Imported'] as cat}<button class="collection" onclick={() => { query = cat; section = 'All items'; }}><span class="collection-dot"></span>{cat}</button>{/each}
    <div class="sidebar-bottom"><div class="secure-card"><div class="secure-icon"><ShieldCheck size={17}/></div><strong>Encrypted on this device.</strong><p>Your vault stays local. Sync is not enabled.</p><div class="secure-status"><span></span>Vault unlocked</div></div><button class="nav-item settings" onclick={() => section = 'Settings'}><Settings size={17}/>Settings</button><button class="nav-item lock-nav" onclick={() => void lock()}><LogOut size={17}/>Lock vault</button></div>
  </aside>
  <main class="main-area"><header class="topbar"><div class="breadcrumb"><span>Vault</span><span class="slash">/</span><strong>{section}</strong></div><div class="top-actions"><span class="encrypted-label"><ShieldCheck size={14}/> Encrypted</span><button class="icon-button" title="Lock vault" onclick={() => void lock()}><LockKeyhole size={18}/></button></div></header>
  <div class="content"><div class="page-heading"><div><div class="eyebrow"><span class="eyebrow-dot"></span>YOUR PRIVATE SPACE</div><h1>{section === 'All items' ? 'Your vault' : section}</h1><p class="subtitle">Your passwords, protected by your master password.</p></div>{#if section !== 'Security' && section !== 'Settings'}<button class="primary" onclick={openAdd}><Plus size={17}/>Add item</button>{/if}</div>
    {#if notice}<div class="notice"><CheckCircle2 size={17}/><span>{notice}</span><button aria-label="Dismiss" onclick={() => notice = ''}><X size={15}/></button></div>{/if}{#if error}<div class="error inline-error"><AlertTriangle size={16}/>{error}<button onclick={() => error = ''}><X size={14}/></button></div>{/if}
    {#if section === 'Security'}
      <div class="stats-grid"><div class="stat-card"><span>Security score</span><div class="stat-number">{security.score}<small>/100</small></div><div class="stat-foot">Local checks only; not a breach scan</div></div><div class="stat-card"><span>Potentially weak passwords</span><div class="stat-number">{security.weak}</div><div class="stat-foot">Short or common patterns</div></div><div class="stat-card"><span>Reused passwords</span><div class="stat-number">{security.reused}</div><div class="stat-foot">Repeated saved values</div></div></div>
      <section class="panel"><div class="section-heading"><div><h2>Security review</h2><p>Checks run locally against entries in this vault.</p></div><button class="secondary" onclick={() => { section = 'All items'; query = ''; }}><RefreshCw size={15}/>Review items</button></div>
      {#if security.weak === 0 && security.reused === 0}<div class="security-good"><CheckCircle2 size={20}/><div><strong>No weak or reused passwords detected by basic checks.</strong><p>This does not guarantee that a password has never been exposed.</p></div></div>{:else}{#each entries.filter(e => e.password && (passwordGrade(e.password) === 'Weak' || entries.filter(other => other.password === e.password).length > 1)) as e}<button class="security-row" onclick={() => { selected = e.id; section = 'All items'; }}><div class="risk-icon"><AlertTriangle size={17}/></div><div><strong>{e.title}</strong><p>{passwordGrade(e.password) === 'Weak' ? 'Potentially weak password' : 'Password reused'}</p></div><span class="risk-label">Review</span></button>{/each}{/if}</section>
      <section class="panel"><h2>Security limitations</h2><p class="muted-text">KLMWarden does not currently check public breach databases, provide browser autofill, or sync across devices. The security score is a simple local heuristic, not a professional audit.</p></section>
    {:else if section === 'Settings'}
      <section class="panel"><h2>Vault settings</h2><div class="setting-row"><div><strong>Automatic locking</strong><p>Lock the vault after inactivity.</p></div><select bind:value={autoLockMinutes} onchange={() => touch()}><option value={1}>1 minute</option><option value={5}>5 minutes</option><option value={10}>10 minutes</option><option value={15}>15 minutes</option></select></div><div class="setting-row"><div><strong>Import passwords</strong><p>Import a CSV export from Chrome, Bitwarden, LastPass, or another manager with compatible columns.</p></div><button class="secondary" onclick={() => csvInput.click()}><Upload size={15}/>Import CSV</button></div><div class="setting-row"><div><strong>Export vault</strong><p>Exports every entry as unencrypted CSV. Protect and delete the export afterward.</p></div><button class="secondary" onclick={() => void exportCsv()}><Download size={15}/>Export CSV</button></div><div class="setting-row danger-row"><div><strong>Lock now</strong><p>Clear the active vault session from the application.</p></div><button class="danger-button" onclick={() => void lock()}><LockKeyhole size={15}/>Lock vault</button></div></section>
      <section class="panel"><h2>Change master password</h2><p class="muted-text">Changing it re-encrypts the vault with a new key. Use a unique password you can remember.</p><form class="change-password-form" onsubmit={(e) => { e.preventDefault(); void changeMasterPassword(); }}><label for="new-master">New master password</label><input id="new-master" type="password" bind:value={newMasterPassword} autocomplete="new-password" required minlength="12"/><label for="confirm-new-master">Confirm new master password</label><input id="confirm-new-master" type="password" bind:value={confirmNewMasterPassword} autocomplete="new-password" required minlength="12"/>{#if masterChangeMessage}<p class="muted-text">{masterChangeMessage}</p>{/if}<button class="primary" type="submit"><ShieldCheck size={15}/>Change master password</button></form></section>
      <section class="panel"><h2>Storage and encryption</h2><p class="muted-text">Encrypted vault file: <code>~/.local/share/klmwarden-desktop/vault.json</code>. Encryption uses Argon2id for key derivation and XChaCha20-Poly1305 authenticated encryption. Keep a safe backup of the encrypted file; if you lose the master password, the vault cannot be recovered.</p></section>
    {:else if section === 'Overview'}
      <div class="stats-grid"><div class="stat-card"><span>Total items</span><div class="stat-number">{entries.length}<small> items</small></div><div class="stat-foot">Saved in encrypted vault</div></div><div class="stat-card"><span>Potentially weak</span><div class="stat-number">{security.weak}</div><div class="stat-foot">Basic local password check</div></div><div class="stat-card"><span>Reused passwords</span><div class="stat-number">{security.reused}</div><div class="stat-foot">Repeated password values</div></div></div>
      <section class="panel"><div class="section-heading"><div><h2>Recently available items</h2><p>Quick access to your saved logins.</p></div><button class="text-button" onclick={() => section = 'All items'}>View all →</button></div>{#if entries.length === 0}<div class="empty-state">Your vault is empty. Add a login or import a CSV export.</div>{:else}<div class="simple-list">{#each entries.slice(0, 5) as e}<button class="simple-row" onclick={() => { selected = e.id; section = 'All items'; }}><span class="service-icon">{e.title.slice(0,2).toUpperCase()}</span><span><strong>{e.title}</strong><small>{e.username || 'No username'}</small></span><span class="muted-text">Open →</span></button>{/each}</div>{/if}</section>
    {:else}
      <section class="vault-section"><div class="vault-browser"><div class="item-list"><div class="search-wrap"><Search size={16}/><input bind:value={query} placeholder="Search your vault…"/><span class="item-count">{filtered.length}</span></div><div class="list-label">SAVED LOGINS <span>{filtered.length}</span></div><div class="items-scroll">{#each filtered as entry (entry.id)}<button class:chosen={current?.id === entry.id} class="item-row" onclick={() => { selected = entry.id; showPassword = false; }}><div class="service-icon">{entry.title.slice(0,2).toUpperCase()}</div><div class="item-main"><strong>{entry.title}</strong><span>{entry.username || 'No username'}</span></div></button>{/each}{#if !filtered.length}<div class="empty-state">No logins yet. Add one or import a CSV.</div>{/if}</div><button class="add-list-button" onclick={openAdd}><Plus size={15}/>Add a new login</button><button class="add-list-button" onclick={() => csvInput.click()}><Upload size={15}/>Import CSV</button></div>
        <div class="detail-panel">{#if current}<div class="detail-top"><span class="detail-type"><KeyRound size={13}/> LOGIN</span><div class="detail-buttons"><button class="icon-button small" title="Edit entry" onclick={() => openEdit(current)}>Edit</button><button class="icon-button small" title="Delete entry" onclick={() => void removeEntry()}><Trash2 size={16}/></button></div></div><div class="detail-title-row"><div class="service-icon large">{current.title.slice(0,2).toUpperCase()}</div><div><h3>{current.title}</h3>{#if current.url}<a href={current.url.match(/^https?:\/\//) ? current.url : `https://${current.url}`} target="_blank" rel="noreferrer">{current.url}<Globe size={12}/></a>{:else}<span class="muted-text">No website</span>{/if}</div></div><div class="detail-actions"><button onclick={() => copyText(current.username)}><Copy size={14}/>Copy username</button><button onclick={() => current.url && window.open(current.url.match(/^https?:\/\//) ? current.url : `https://${current.url}`, '_blank', 'noopener')}><Globe size={14}/>Open website</button></div><div class="field-group"><label>USERNAME / EMAIL</label><div class="field-value"><span>{current.username || '—'}</span><button aria-label="Copy username" onclick={() => copyText(current.username)}><Copy size={14}/></button></div></div><div class="field-group"><label>PASSWORD</label><div class="field-value"><span class="password-value">{showPassword ? current.password : '•'.repeat(Math.min(16, Math.max(8, current.password.length)))}</span><button aria-label="Toggle password visibility" onclick={() => showPassword = !showPassword}>{#if showPassword}<EyeOff size={14}/>{:else}<Eye size={14}/>{/if}</button><button aria-label="Copy password" onclick={() => copyText(current.password)}><Copy size={14}/></button></div></div><div class="field-group"><label>WEBSITE</label><div class="field-value"><span>{current.url || '—'}</span><button aria-label="Copy website" onclick={() => copyText(current.url)}><Copy size={14}/></button></div></div><div class="field-group"><label>CATEGORY</label><div class="field-value"><span>{current.category || 'Personal'}</span></div></div>{#if current.notes}<div class="field-group"><label>NOTES</label><div class="notes-value">{current.notes}</div></div>{/if}<div class="detail-bottom"><div><span>Last updated</span><strong>{new Date(current.updatedAt * 1000).toLocaleString()}</strong></div></div>{:else}<div class="empty-state detail-empty"><KeyRound size={26}/><strong>Your vault is empty</strong><p>Add a login or import from another password manager.</p><button class="primary" onclick={openAdd}><Plus size={16}/>Add login</button></div>{/if}</div></div></section>
    {/if}
    <footer><span>© 2026 KLMWarden</span><span><span class="footer-dot"></span> Local encrypted storage · No cloud sync</span></footer>
  </div></main>
</div>
<input bind:this={csvInput} class="hidden-input" type="file" accept=".csv,text/csv" onchange={importCsv}/>
{#if modal}<div class="modal-backdrop" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) modal = false; }}><section class="modal" role="dialog" aria-modal="true" aria-labelledby="modal-title"><div class="modal-head"><div><div class="eyebrow">{editing ? 'EDIT ENTRY' : 'NEW ENTRY'}</div><h2 id="modal-title">{editing ? 'Update login' : 'Add a login'}</h2></div><button class="icon-button" aria-label="Close dialog" onclick={() => modal = false}><X size={18}/></button></div><form onsubmit={(e) => { e.preventDefault(); void saveEntry(); }}><label for="entry-title">Name</label><input id="entry-title" bind:value={form.title} required placeholder="e.g. GitHub"/><label for="entry-username">Username or email</label><input id="entry-username" bind:value={form.username} autocomplete="off" placeholder="you@example.com"/><label for="entry-password">Password</label><div class="password-input"><input id="entry-password" bind:value={form.password} autocomplete="new-password" type={showPassword ? 'text' : 'password'} placeholder="Password"/><button type="button" class="secondary" onclick={() => showPassword = !showPassword}>{#if showPassword}<EyeOff size={15}/>{:else}<Eye size={15}/>{/if}</button><button type="button" class="secondary" onclick={generatePassword}>Generate</button></div><small>Generator grade: {passwordGrade(form.password)}</small><label for="entry-url">Website</label><input id="entry-url" bind:value={form.url} placeholder="https://example.com"/><label for="entry-category">Category</label><select id="entry-category" bind:value={form.category}><option>Personal</option><option>Work</option><option>Email</option><option>Developer</option><option>Finance</option><option>Social</option><option>Imported</option></select><label for="entry-notes">Notes</label><textarea id="entry-notes" bind:value={form.notes} rows="3" placeholder="Optional notes"></textarea>{#if error}<div class="error">{error}</div>{/if}<div class="modal-actions"><button type="button" class="secondary" onclick={() => modal = false}>Cancel</button><button class="primary" type="submit" disabled={busy}><CheckCircle2 size={16}/>{editing ? 'Save changes' : 'Save securely'}</button></div></form></section></div>{/if}
{/if}
