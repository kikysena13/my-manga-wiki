const themeButton=document.querySelector('.theme-toggle');
themeButton?.addEventListener('click',()=>{const root=document.documentElement;const next=root.dataset.theme==='dark'?'light':'dark';root.dataset.theme=next;localStorage.setItem('a-theme',next)});
const navToggle=document.querySelector('.nav-toggle');
const nav=document.querySelector('.main-nav');
navToggle?.addEventListener('click',()=>{const open=nav.classList.toggle('open');navToggle.setAttribute('aria-expanded',String(open))});

const currentPath=window.location.pathname.replace(/\/+$/,'')||'/';
document.querySelectorAll('.main-nav a[href]').forEach((link)=>{
  if(link.id==='random-article') return;
  const linkPath=new URL(link.href,window.location.origin).pathname.replace(/\/+$/,'')||'/';
  if(linkPath==='/'?currentPath==='/':currentPath===linkPath||currentPath.startsWith(`${linkPath}/`)){
    link.setAttribute('aria-current','page');
  }
});

const randomLink=document.querySelector('#random-article');
if(randomLink){
  const articles=[
    '/characters/mayien/','/characters/kael/','/characters/sizuki/','/characters/lyr-aven/','/characters/maestro-senn/',
    '/locations/hollow-meridian/','/organizations/the-unbound/','/organizations/sapphire-court/',
    '/abilities/ember-seal/','/events/the-ashen-crossing/','/lore/the-first-stars/',
    '/weapons/meridian-key/','/species/star-born/','/story-arcs/first-eclipse/',
    '/chapters/chapter-01/'
  ];
  randomLink.addEventListener('click',(event)=>{
    event.preventDefault();
    const choice=articles[Math.floor(Math.random()*articles.length)];
    location.href=choice;
  });
}
