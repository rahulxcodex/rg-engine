// Desktop front end. The field does not start ticking behind the title.
export function titleScreen(start) {
  const title = document.createElement('dialog');
  title.id = 'title-screen';
  title.innerHTML = `
    <svg viewBox="0 0 900 600" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      <circle cx="675" cy="225" r="120" fill="#eab077"/>
      <path fill="#53655c" d="M0 340L420 305 503 340 646 252 701 273 830 193 900 228V600H0Z"/>
      <path fill="#243b39" d="M0 390L540 370 723 315 900 290V600H0Z"/>
      <g stroke="#101e20" fill="#101e20">
        <path d="M545 354L738 303 833 319V450H545Z"/>
        <path stroke-width="8" d="M702 330V120M673 154H731M680 164H724M830 305V219M817 232H843"/>
        <path stroke-width="2" fill="none" d="M0 33Q540 330 680 154Q766 268 817 232Q875 248 900 232M0 85Q530 324 720 154Q790 253 843 232L900 209"/>
        <path d="M667 115L697 126V134L667 146Z"/>
        <path d="M0 432L900 399V600H0Z"/>
      </g>
      <path stroke="#f19764" stroke-width="9" d="M749 331V365M732 348H766"/>
      <path fill="#ddb577" d="M617 369h25v13h-25zm34 0h25v13h-25zm34 0h25v13h-25z"/>
    </svg>
    <section><small>DEADZONE　 /　 KARST VALLEY</small>
    <h1>SECOND<br>BELL</h1>
    <p>01　 /　 Take a number</p>
    <button>Start Game</button><button>Restore journey</button><button>Quit</button>
    <p><label>Graphics　<select id="quality"><option value="high">High</option><option value="low">Performance</option></select></label></p>
    <footer>WASD　Move　　 E / Q　Interact　　 P　Pause</footer></section>`;
  document.body.append(title);
  const quality=title.querySelector('#quality');
  if (localStorage.getItem('second-bell-graphics')==='low') quality.value='low';
  quality.onchange=()=>localStorage.setItem('second-bell-graphics',quality.value);
  title.addEventListener('cancel', event => event.preventDefault());
  title.querySelectorAll('button').forEach((button, i) => {
    button.onclick = () => {
      if (i===2) return window.close();
      title.close();
      title.remove();
      start(i === 1);
    };
  });
  title.showModal();
}
