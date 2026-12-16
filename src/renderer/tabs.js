const ALL_TABS = [
  { id: 'home', icon: 'home', title: 'Home' },
  { id: 'assistant', icon: 'sparkle', title: 'Assistant' },
  { id: 'music', icon: 'music', title: 'Music' },
  { id: 'tasks', icon: 'list', title: 'Tasks' },
  { id: 'focus', icon: 'timer', title: 'Focus' },
  { id: 'shelf', icon: 'inbox', title: 'Shelf' },
  { id: 'clipboard', icon: 'clipboard', title: 'Clipboard' },
  { id: 'launcher', icon: 'grid', title: 'Launcher' },
  { id: 'system', icon: 'cpu', title: 'System' },
  { id: 'agent', icon: 'claude', title: 'Claude' },
  { id: 'wallpaper', icon: 'image', title: 'Wallpaper' },
  { id: 'power', icon: 'power', title: 'Power' }
];
const DEFAULT_TABS = ['home', 'assistant', 'music', 'tasks', 'focus', 'clipboard', 'launcher', 'system'];
function normalizeTabs(value) {
  const items = Array.isArray(value) ? value.filter(id=>ALL_TABS.some(t=>t.id===id)) : [];
  return [...new Set(items.length ? items : DEFAULT_TABS)];
}
