window.addEventListener('DOMContentLoaded',()=>{
  const input=document.querySelector('#search-input');
  const status=document.querySelector('#search-status');
  const results=document.querySelector('#search-results');
  if(!input||typeof elasticlunr==='undefined'||!window.searchIndex)return;
  const index=elasticlunr.Index.load(window.searchIndex);
  function render(query){
    results.innerHTML='';
    if(!query.trim()){status.textContent='Enter a title, character, location, or ability.';return}
    const matches=index.search(query,{expand:true}).slice(0,20);
    status.textContent=`${matches.length} result${matches.length===1?'':'s'} for “${query}”`;
    if(!matches.length){results.innerHTML='<p>No entries found. Try another name or topic.</p>';return}
    matches.forEach(match=>{
      const item=index.documentStore.getDoc(match.ref);
      const link=document.createElement('a');link.className='search-result';link.href=item.ref;
      const thumb=document.createElement('div');thumb.innerHTML='<span aria-hidden="true">A</span>';
      const copy=document.createElement('div');
      copy.innerHTML=`<h2>${item.title||'Untitled'}</h2><p>${item.description||item.body?.slice(0,150)||''}</p>`;
      link.append(thumb,copy);results.append(link);
    });
  }
  const params=new URLSearchParams(location.search);const initial=params.get('q')||'';input.value=initial;render(initial);
  input.addEventListener('input',()=>{const url=new URL(location);url.searchParams.set('q',input.value);history.replaceState({},'',url);render(input.value)});
});
