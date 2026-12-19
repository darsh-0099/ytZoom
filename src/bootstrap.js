(() => {
  const host = location.hostname.toLowerCase();
  if (!(host === 'youtube.com' || host.endsWith('.youtube.com'))) return;
  // Seed YouTube's own wide-player preference before its client initializes.
  if (!window.__ytzoomWide) {
    document.cookie = 'wide=1; path=/; SameSite=Lax; Secure';
    window.__ytzoomWide = true;
  }
  const root = document.documentElement;
  if (!root || document.getElementById('ytzoom-chat-policy')) return;
  const style = document.createElement('style');
  style.id = 'ytzoom-chat-policy';
  style.textContent = 'html:not([data-ytzoom-chat-open]) ytd-live-chat-frame #chatframe { display: none !important; }';
  root.appendChild(style);
})();
