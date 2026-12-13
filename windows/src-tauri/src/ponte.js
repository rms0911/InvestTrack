// Ponte da moldura do Windows (CLAUDE.md §97). Roda antes da página, em toda carga.
// A página do InvestTrack já conversa com a moldura do Android por window.Capacitor e pelo
// plugin "Pasta". Esta ponte fala a MESMA língua, por cima dos comandos do Tauri — assim a
// página publicada é uma só para os dois apps, e só os textos mudam pela plataforma.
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
  var ouvintes=[];
  var Pasta={
    escolher:function(o){return chama("pasta_escolher",{chave:o&&o.chave});},
    status:function(o){return chama("pasta_status",{chave:o&&o.chave});},
    esquecer:function(o){return chama("pasta_esquecer",{chave:o&&o.chave});},
    gravar:function(o){o=o||{};return chama("pasta_gravar",{chave:o.chave,nome:o.nome,texto:o.texto==null?null:o.texto,base64:o.base64==null?null:o.base64});},
    gravarAuto:function(o){o=o||{};return chama("pasta_gravar_auto",{chave:o.chave,prefixo:o.prefixo,data:o.data,texto:o.texto,manter:o.manter});},
    ler:function(o){o=o||{};return chama("pasta_ler",{chave:o.chave,nome:o.nome});},
    addListener:function(ev,cb){
      var h={ev:ev,cb:cb,remove:function(){ouvintes=ouvintes.filter(function(x){return x!==h;});return Promise.resolve();}};
      ouvintes.push(h);return Promise.resolve(h);
    }
  };
  window.Capacitor={
    isNativePlatform:function(){return true;},
    getPlatform:function(){return "windows";},
    Plugins:{Pasta:Pasta}
  };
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
