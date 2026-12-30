// Ponte da moldura do Windows (CLAUDE.md §97). Roda antes da página, em toda carga.
// A página do InvestTrack já conversa com a moldura do Android por window.Capacitor e pelo
// plugin "Pasta". Esta ponte fala a MESMA língua, por cima dos comandos do Tauri — assim a
// página publicada é uma só para os dois apps, e só os textos mudam pela plataforma.
// 1.1.0 (§98): a capa do Windows Hello e os plugins "Trava" e "LocalNotifications".
(function(){
  if(location.origin!=="https://rms0911.github.io")return;   // só o app; nunca outro site
  var I=function(){return window.__TAURI_INTERNALS__;};
  var emVoo=0, ultimo=0;       // gravações em andamento: fechar nunca corta uma no meio
  function chama(cmd,args){
    return new Promise(function(ok,err){
      var t=I();
      if(!t||!t.invoke){var e=new Error("A moldura do Windows não respondeu.");e.code="FALHA";return err(e);}
      emVoo++;
      var sai=function(){emVoo--;ultimo=Date.now();};
      t.invoke(cmd,args||{}).then(function(r){sai();ok(r);},function(x){
        sai();
        var e=new Error((x&&x.message)||String(x||"Falha."));
        if(x&&x.code)e.code=x.code;
        err(e);
      });
    });
  }
  // Chamadas que NÃO seguram o fechar (trava, agenda): só as gravações e o aviso contam.
  function livre(cmd,args){
    var t=I();
    if(!t||!t.invoke){var e=new Error("A moldura do Windows não respondeu.");e.code="FALHA";return Promise.reject(e);}
    return t.invoke(cmd,args||{}).then(null,function(x){var e=new Error((x&&x.message)||String(x||"Falha."));if(x&&x.code)e.code=x.code;throw e;});
  }
  var ouvintes=[];
  function ouve(ev,cb){
    var h={ev:ev,cb:cb,remove:function(){ouvintes=ouvintes.filter(function(x){return x!==h;});return Promise.resolve();}};
    ouvintes.push(h);return Promise.resolve(h);
  }

  // ── Windows Hello: a capa (§98) ─────────────────────────────────────────────
  // Quem decide é a moldura (trava_estado). Até ela responder a página fica ESCONDIDA; travado,
  // uma capa opaca cobre tudo e o Windows Hello é pedido UMA vez por trava (cancelou, fica o
  // botão). 🔴 Erro da moldura destrava: o usuário nunca fica preso fora (regra do §96.2).
  var ATR="data-it-trava", capa=null, travado=true, pedindo=false;
  function noDom(cb){
    if(document.documentElement)return cb();
    var mo=new MutationObserver(function(){if(document.documentElement){mo.disconnect();cb();}});
    mo.observe(document,{childList:true,subtree:true});
  }
  function esconde(){noDom(function(){
    var h=document.documentElement;h.setAttribute(ATR,"1");
    if(document.getElementById("it-trava-css"))return;
    var s=document.createElement("style");s.id="it-trava-css";
    s.textContent="html["+ATR+"]>body{visibility:hidden!important}"+
      "#it-capa{position:fixed;inset:0;z-index:2147483647;background:#0f172a;color:#e2e8f0;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:12px;font-family:'Segoe UI',system-ui,sans-serif}"+
      "#it-capa button{margin-top:8px;background:#2563eb;color:#fff;border:0;border-radius:12px;padding:10px 28px;font-size:15px;font-weight:600;cursor:pointer}"+
      "#it-capa-msg{font-size:12px;color:#fca5a5;min-height:16px;max-width:420px;text-align:center}";
    h.appendChild(s);
  });}
  function msg(t){var m=document.getElementById("it-capa-msg");if(m)m.textContent=t||"";}
  function mostraCapa(){noDom(function(){
    esconde();
    if(capa&&capa.isConnected)return;
    capa=document.createElement("div");capa.id="it-capa";
    capa.innerHTML='<div style="font-size:44px">\uD83D\uDD12</div>'+
      '<div style="font-size:19px;font-weight:700">InvestTrack bloqueado</div>'+
      '<div style="font-size:13px;color:#94a3b8">Use o Windows Hello (rosto, digital ou PIN) para desbloquear.</div>'+
      '<button type="button" id="it-capa-bt">Desbloquear</button><div id="it-capa-msg"></div>';
    document.documentElement.appendChild(capa);
    capa.querySelector("#it-capa-bt").addEventListener("click",pede);
  });}
  function abre(){travado=false;noDom(function(){
    document.documentElement.removeAttribute(ATR);
    if(capa){capa.remove();capa=null;}
  });}
  function pede(){
    if(pedindo)return;pedindo=true;msg("");
    livre("trava_pedir").then(function(r){pedindo=false;
      if(r&&r.travado===false)abre();else if(!(r&&r.emCurso))msg((r&&r.motivo)||"");},
      function(){pedindo=false;abre();});
  }
  // A moldura chama ao voltar depois de 5 min fora, e no "Bloquear agora".
  window.__itTrava=function(){travado=true;mostraCapa();pede();};
  // Travado, o teclado não chega à página escondida (só à capa).
  window.addEventListener("keydown",function(e){
    if(travado&&!(capa&&capa.contains(e.target))){e.stopImmediatePropagation();e.preventDefault();}
  },true);
  esconde();
  var respondeu=false;
  livre("trava_estado").then(function(r){respondeu=true;if(r&&r.travado){mostraCapa();pede();}else abre();},
    function(){respondeu=true;abre();});
  setTimeout(function(){if(!respondeu)abre();},10000);
  var Trava={
    status:function(){return livre("trava_status");},
    ligar:function(o){return livre("trava_ligar",{ligada:!!(o&&o.ligada)});},
    bloquear:function(){return livre("trava_bloquear");}
  };

  // ── Avisos: o plugin "LocalNotifications" de faz de conta (§98) ──────────────
  // Decisão do Rodrigo: no Windows os avisos chegam COM O APP ABERTO. A página agenda como no
  // Android; a agenda fica aqui, e a cada AVISO_PASSO_MS o que venceu vira aviso do Windows.
  // A lista também vai para a moldura (avisos_guardar): o que vencer com o app fechado aparece
  // na próxima abertura (avisos_atrasados), se for dos últimos 7 dias.
  var AVISO_PASSO_MS=15000, tiposAcao={}, agenda=[];
  function mini(n,at){
    return{id:n.id,at:at,titulo:String(n.title||""),corpo:String(n.body||""),
      acoes:(tiposAcao[n.actionTypeId]||[]).map(function(a){return{id:String(a.id),titulo:String(a.title||a.id)};}),
      extra:n.extra||{}};
  }
  function mostra(x){return chama("aviso_mostrar",{titulo:x.titulo,corpo:x.corpo,acoes:x.acoes||[],extra:x.extra||{}}).then(null,function(){});}
  function guarda(){return livre("avisos_guardar",{lista:agenda}).then(null,function(){});}
  function vence(){
    var t=Date.now(), ja=agenda.filter(function(x){return x.at<=t;});
    if(!ja.length)return;
    agenda=agenda.filter(function(x){return x.at>t;});
    ja.forEach(mostra);guarda();
  }
  setInterval(vence,AVISO_PASSO_MS);
  var z=function(n){return(n<10?"0":"")+n;};
  livre("avisos_atrasados").then(function(r){r=r||{};
    (r.futuros||[]).forEach(function(x){if(!agenda.some(function(y){return y.id===x.id;}))agenda.push(x);});
    (r.atrasados||[]).forEach(function(x){var d=new Date(x.at);
      mostra({titulo:x.titulo,corpo:"Do dia "+z(d.getDate())+"/"+z(d.getMonth()+1)+" (o app estava fechado): "+x.corpo,acoes:x.acoes,extra:x.extra});});
  },function(){});
  var LN={
    createChannel:function(){return Promise.resolve();},
    registerActionTypes:function(o){((o&&o.types)||[]).forEach(function(t){tiposAcao[t.id]=t.actions||[];});return Promise.resolve();},
    checkPermissions:function(){return livre("aviso_permissao");},
    requestPermissions:function(){return livre("aviso_permissao");},
    getPending:function(){return Promise.resolve({notifications:agenda.map(function(x){return{id:x.id};})});},
    cancel:function(o){var ids=((o&&o.notifications)||[]).map(function(n){return n.id;});
      agenda=agenda.filter(function(x){return ids.indexOf(x.id)<0;});return guarda();},
    schedule:function(o){
      var L=(o&&o.notifications)||[], agora=Date.now(), mudou=false, ja=[];
      L.forEach(function(n){
        var at=n.schedule&&n.schedule.at?Date.parse(n.schedule.at):NaN;
        agenda=agenda.filter(function(x){return x.id!==n.id;});
        if(at>agora){agenda.push(mini(n,at));mudou=true;}else ja.push(mini(n,agora));
      });
      return Promise.all(ja.map(mostra)).then(function(){return mudou?guarda():null;})
        .then(function(){return{notifications:L.map(function(n){return{id:n.id};})};});
    },
    addListener:ouve
  };
  // Tocar no aviso (ou em "Já declarei") chega da moldura no formato do plugin do Android.
  window.__itAvisoAcao=function(o){o=o||{};
    ouvintes.forEach(function(h){if(h.ev==="localNotificationActionPerformed"){
      try{h.cb({actionId:String(o.acao||"tap"),notification:{extra:o.extra||{}}});}catch(e){}}});
  };

  var Pasta={
    escolher:function(o){return chama("pasta_escolher",{chave:o&&o.chave});},
    status:function(o){return chama("pasta_status",{chave:o&&o.chave});},
    esquecer:function(o){return chama("pasta_esquecer",{chave:o&&o.chave});},
    gravar:function(o){o=o||{};return chama("pasta_gravar",{chave:o.chave,nome:o.nome,texto:o.texto==null?null:o.texto,base64:o.base64==null?null:o.base64});},
    gravarAuto:function(o){o=o||{};return chama("pasta_gravar_auto",{chave:o.chave,prefixo:o.prefixo,data:o.data,texto:o.texto,manter:o.manter});},
    ler:function(o){o=o||{};return chama("pasta_ler",{chave:o.chave,nome:o.nome});},
    addListener:ouve
  };
  // §101 (1.2.0): a consulta das cotações por fora da página (lista fechada de domínios no Rust).
  // Não segura o fechar (`livre`): cotação não é gravação.
  var Rede={get:function(o){return livre("rede_get",{url:o&&o.url});},
    // §132 (1.4.0): o histórico do Tesouro, já filtrado pelos títulos pedidos.
    tesouro:function(o){o=o||{};return livre("rede_tesouro",{url:o.url,vencimentos:o.vencimentos,desde:o.desde});}};
  // §120 (1.2.1): a versão desta moldura (o app mostra "App Windows 1.2.1" ao lado da versão).
  var Info={versao:function(){return livre("info_versao");}};
  window.Capacitor={
    isNativePlatform:function(){return true;},
    getPlatform:function(){return "windows";},
    Plugins:{Pasta:Pasta,Trava:Trava,Rede:Rede,Info:Info}
  };
  // 🔴 Os avisos só aparecem para a página que sabe da chave "Avisar neste aparelho" (v70.96+,
  // que liga __itAvisosWindows). A página v70.94 do principal agendaria tudo no PC também — e
  // o mesmo aviso chegaria às 9h no celular e no PC, o que o Rodrigo não quer.
  Object.defineProperty(window.Capacitor.Plugins,"LocalNotifications",{enumerable:true,
    get:function(){return window.__itAvisosWindows?LN:undefined;}});
  // Chamada pela moldura quando o usuário fecha a janela: avisa a página ("pausa", como no
  // Android), espera o backup que ela disparou e só então pede para fechar. Se a página não
  // disparou nada, fecha logo. A moldura tem o seu próprio prazo, caso isto nunca responda.
  window.__itFechar=function(){
    try{window.__itAutoPromessa=null;}catch(e){}
    ouvintes.forEach(function(h){if(h.ev==="pausa"){try{h.cb({});}catch(e){}}});
    // Espera a promessa da página (v70.95+) E que nenhuma gravação esteja em andamento há
    // 600 ms (página mais antiga, sem a promessa). Teto de 15 s; a moldura ainda tem o dela.
    var t0=Date.now(), pronta=false, feito=false;
    var fim=function(){if(feito)return;feito=true;
      var t=I();if(t&&t.invoke)t.invoke("fechar_ok",{}).catch(function(){});};
    setTimeout(function(){
      var p=window.__itAutoPromessa;
      if(p&&typeof p.then==="function")p.then(function(){pronta=true;},function(){pronta=true;});
      else pronta=true;
      (function olha(){
        if(feito)return;
        if(Date.now()-t0>15000)return fim();
        if(pronta&&emVoo===0&&Date.now()-Math.max(ultimo,t0)>=600)return fim();
        setTimeout(olha,100);
      })();
    },0);
  };
})();
