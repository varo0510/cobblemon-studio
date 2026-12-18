// La app abre en el estudio; lo demás es «Taller».
import { prueba, ok, fin } from './arnes.mjs';
const invoke = { project_open: ({ path }) => ({ root: path, name: 'mio' }), pack_info: () => ({ exists: true }), pack_detail: () => ({ exists: true, groups: {}, total: 0 }), list_models: () => ({ models: [] }), install_update: () => 'none' };
const visible = id => `(e=>!!e&&getComputedStyle(e).display!=='none'&&getComputedStyle(e).visibility!=='hidden'&&e.getBoundingClientRect().width>0)(document.querySelector('${id}'))`;
const enEstudio = `document.body.classList.contains('modo-estudio')`;

await prueba('/index.html', async p => {
  await p.hasta(`document.querySelector('#estudioHost iframe')?.contentDocument?.readyState==='complete'`, 'el estudio');
  ok('sin pack: abre en el estudio y no pide pack', await p.ev(`return ${enEstudio}&&${visible('#estudioHost')}`));
  ok('el estudio ocupa toda la ventana y nada lo tapa', await p.ev(`const r=document.querySelector('#estudioHost iframe').getBoundingClientRect();return r.width===innerWidth&&r.height===innerHeight&&[[9,9],[700,20],[700,460],[1430,900]].every(([x,y])=>document.elementFromPoint(x,y).tagName==='IFRAME')`));
  await p.ev(`document.querySelector('#estudioHost iframe').contentWindow.__x=1;await document.querySelector('#estudioHost iframe').contentWindow.parent.irTaller()`);
  ok('Taller sin pack: pide elegir uno', await p.ev(`return !${enEstudio}&&!document.querySelector('#launcher').classList.contains('hide')&&!${visible('#estudioHost')}`));
  await p.clic('#lcEstudio');
  ok('y se puede volver al estudio, con la misma escena', await p.ev(`return ${enEstudio}&&document.querySelector('#estudioHost iframe').contentWindow.__x===1`));
}, { invoke });

await prueba('/index.html', async p => {
  await p.hasta(`typeof lastRoot!=='undefined'&&lastRoot`, 'el pack de la última vez');
  ok('con pack: también abre en el estudio', await p.ev(`return ${enEstudio}`));
  await p.hasta(`document.querySelector('#estudioHost iframe')?.contentDocument?.readyState==='complete'`, 'el estudio');
  await p.ev(`document.querySelector('#estudioHost iframe').contentWindow.__x=1;await irTaller()`);
  ok('Taller con pack: el menú de siempre', await p.ev(`return ${visible('#appside')}&&${visible('.topbar')}&&document.querySelector('#launcher').classList.contains('hide')`));
  await p.ev(`openFrameTab('anim')`); ok('las páginas del Taller siguen abriendo', await p.ev(`return ${visible('#frameScreen iframe[data-frame=anim]')}`));
  await p.clic('#btnEstudio'); ok('botón Estudio', await p.ev(`return ${enEstudio}`));
  await p.ev(`await irTaller();navPhoto()`); ok('«Modo foto» del menú lleva al estudio', await p.ev(`return ${enEstudio}`));
  await p.ev(`document.querySelector('#estudioHost iframe').contentWindow.csFrameDirty=()=>true;await updInstall()`);
  ok('actualizar con la escena a medias pregunta', await p.ev(`return csComputeUnsaved()===true&&/sin guardar/.test(document.querySelector('#updMsg').textContent)`) && !p.llamadas.some(x => x[0] === 'install_update'));
  ok('el aviso se ve entero, arriba y sin tapar las esquinas', await p.ev(`const r=document.querySelector('#updBanner').getBoundingClientRect();return r.top>=0&&r.bottom<140&&r.left>300&&r.right<innerWidth-300`));
  await p.ev(`window.confirm=()=>{window.__c=1;return true};openProject(lastRoot,'otra vez')`);
  ok('cambiar de pack no toca la escena ni pregunta por ella', await p.ev(`return csLeaveOk()===true&&!window.__c&&document.querySelector('#estudioHost iframe').contentWindow.__x===1`));
}, { invoke, antes: `try{localStorage.setItem('cs_current',JSON.stringify({root:'C:/mio',name:'mio'}))}catch(e){}` });
fin();
