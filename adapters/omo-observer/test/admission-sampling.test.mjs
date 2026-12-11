import test from 'node:test';
import assert from 'node:assert/strict';
import {createHash,createHmac} from 'node:crypto';
import {once,EventEmitter} from 'node:events';
import {mkdir,mkdtemp,readdir,rm,writeFile} from 'node:fs/promises';
import {createServer} from 'node:net';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {setImmediate} from 'node:timers/promises';
import install from '../index.mjs';
import {json} from '../io.mjs';

async function waitFor(read,message){
  const end=Date.now()+2000;
  while(Date.now()<end){
    const value=await read();
    if(value)return value;
    await setImmediate();
  }
  assert.fail(message);
}

test('a dedicated receipt verifies and samples the authenticated host without a timer tick, with one follow-up when busy',
 {skip:process.platform!=='linux'},async t=>{
  const directory=await mkdtemp(join(tmpdir(),'bdi-admission-'));
  const tasks=join(directory,'tasks'),keys=join(directory,'rpc','keys'),endpoint=join(directory,'host.sock');
  const handlers=new Map(),events=new EventEmitter(),sockets=new Set();
  const server=createServer(),oldEnv={...process.env};
  t.after(async()=>{
    await handlers.get('session_shutdown')?.();
    for(const socket of sockets)socket.destroy();
    if(server.listening)await new Promise(resolve=>server.close(resolve));
    process.env=oldEnv;
    await rm(directory,{recursive:true,force:true});
  });
  await mkdir(tasks);await mkdir(keys,{recursive:true});
  Object.assign(process.env,{BDI_OBSERVER_DIRECTORY:directory,BDI_TASK_DIRECTORY:tasks,BDI_PROJECT:'orchard',OMO_AGENT_DIR:directory});
  delete process.env.BDI_OMO_PRIVATE_VERSION;
  const parent='parent-orchard',branch=[],rows=[],receipts=[];
  for(const fruit of ['apple','pear','plum']){
    const task=`st_${fruit}`,child=`child-${fruit}`,sessionPath=`/orchard/${fruit}.jsonl`;
    await writeFile(join(tasks,task+'.json'),JSON.stringify({task_id:task,parent_session_id:parent,child_session_id:child,
      created_at:'2026-01-01T00:00:00Z',status:'running',host_session:{socket:endpoint,session_path:sessionPath}}));
    rows.push({durableSessionId:child,sessionPath,sessionId:fruit,context:{task_id:task,parent_session_id:parent}});
    const toolCallId=`call-${fruit}`;
    branch.push({type:'custom',customType:'qrclip-beads-dispatch-start',data:{toolCallId,attempts:[{id:`bead-${fruit}`,attempt:`attempt-${fruit}`}]}},
      {type:'custom',customType:'qrclip-beads-dispatch-result',data:{toolCallId,failures:[]}});
    receipts.push({parent,toolCallId,details:{items:[{task_id:task,status:'running'}]}});
  }
  const launchId='orchard-host',key='ab'.repeat(32),serverNonce='orchard-server-nonce';
  await writeFile(join(keys,launchId),JSON.stringify({endpoint,launch_id:launchId,key}),{mode:0o600});
  const mac=parts=>createHmac('sha256',Buffer.from(key,'hex')).update(parts.join('\n')).digest('hex');
  const reads=[];
  let releaseFirst;
  server.on('connection',socket=>{
    sockets.add(socket);socket.once('close',()=>sockets.delete(socket));socket.setEncoding('utf8');
    let buffer='',nonce,authenticated=false;
    socket.on('data',chunk=>{
      buffer+=chunk;
      while(buffer.includes('\n')){
        const end=buffer.indexOf('\n'),req=JSON.parse(buffer.slice(0,end));buffer=buffer.slice(end+1);
        const send=(data,success=true)=>socket.write(JSON.stringify({id:req.id,success,data})+'\n');
        if(req.type==='get_protocol_info'){
          nonce=req.auth.client_nonce;
          send({instanceId:launchId,auth:{launch_id:launchId,server_nonce:serverNonce,
            server_proof:mac(['senpi-rpc-server',launchId,nonce,serverNonce])}});
        }else if(req.type==='authenticate'){
          authenticated=req.client_proof===mac(['senpi-rpc-client',launchId,serverNonce,nonce]);send({},authenticated);
        }else if(authenticated&&req.type==='list_sessions'){
          // Plum deliberately has no task-qualified route despite the status hint.
          send({sessions:rows.map(row=>row.sessionId==='plum'?{...row,context:{task_id:'st_unrelated',parent_session_id:parent}}:row)});
        }else if(authenticated&&req.type==='get_state'){
          reads.push(req.sessionId);
          const reply=()=>send({sessionId:`child-${req.sessionId}`,isStreaming:req.sessionId==='apple',lifecycle:{persisted:true}});
          if(reads.length===1)releaseFirst=reply;else reply();
        }else send({},false);
      }
    });
  });
  server.listen(endpoint);await once(server,'listening');

  // Keep filesystem and socket I/O real, but control the wake and interval.
  t.mock.timers.enable({apis:['setTimeout','setInterval']});
  await install({events,on:(name,fn)=>handlers.set(name,fn)});
  handlers.get('session_start')({},{
    cwd:'/orchard',sessionManager:{getSessionId:()=>parent,getBranch:()=>branch},isIdle:()=>true,
  });
  t.mock.timers.tick(250);
  const frameFile=await waitFor(async()=>(await readdir(directory)).find(name=>name.startsWith('frame-')&&name.endsWith('.json')),
    'initial frame did not arrive');
  const frame=()=>json(join(directory,frameFile));
  const cacheName='admission-'+createHash('sha256').update(JSON.stringify([{project:'orchard',taskDirectory:tasks},parent])).digest('hex')+'.json';
  for(const [index,receipt] of receipts.entries()){
    events.emit('bdi:guarded-native-receipt',receipt);
    await waitFor(async()=>json(join(directory,cacheName)).then(cache=>cache.admissions.length===index+1,
      error=>{if(error.code!=='ENOENT')throw error;return false;}),'verified admission was not saved without a timer tick');
    if(index===0)await waitFor(()=>releaseFirst,'no authenticated sample after saving the admission without another timer');
  }
  assert.deepEqual(reads,['apple'],'later receipts must not overlap an in-flight sample');
  releaseFirst();
  const result=await waitFor(async()=>{const f=await frame();return f.admissions.length===3&&f;},
    'the in-flight sample did not drain the coalesced follow-up');
  assert.deepEqual(result.workers.filter(w=>w.task).map(w=>[w.task,w.execution,w.source]).sort(),[
    ['st_apple','active','authenticated-host-baseline'],['st_pear','inactive','authenticated-host-baseline'],
  ]);
  assert.deepEqual([...reads].sort(),['apple','apple','pear']);
  // Advance only the ordinary interval; it still publishes the next sample.
  t.mock.timers.tick(1000);
  const periodic=await waitFor(async()=>{const f=await frame();return f.sequence>result.sequence&&f;},'periodic sample did not arrive');
  assert.equal(periodic.sequence,result.sequence+1);
  assert.deepEqual([...reads].sort(),['apple','apple','apple','pear','pear']);
 });

test('duplicate wakes keep the first dispatch identity in frames and cache, including after reload',async t=>{
  const directory=await mkdtemp(join(tmpdir(),'bdi-repeat-'));
  const tasks=join(directory,'tasks'),oldEnv={...process.env};
  const parent='parent-orchard',task='st_apple',toolCallId='call-apple';
  const bead='bead-apple',attempt='attempt-apple',created='2026-01-01T00:00:00Z';
  const nativeFile=join(tasks,task+'.json');
  const native={task_id:task,parent_session_id:parent,created_at:created};
  const branch=[],events=new EventEmitter(),handlers=new Map();
  const ctx={cwd:'/orchard',sessionManager:{getSessionId:()=>parent,getBranch:()=>branch},isIdle:()=>true};
  const addReceipt=call=>{
    branch.push({type:'custom',customType:'qrclip-beads-dispatch-start',data:{toolCallId:call,attempts:[{id:bead,attempt}]}},
      {type:'custom',customType:'qrclip-beads-dispatch-result',data:{toolCallId:call,failures:[]}});
    return {parent,toolCallId:call,details:{items:[{task_id:task,status:'pending'}]}};
  };
  const receipt=addReceipt(toolCallId);
  const dedicated=e=>events.emit('bdi:guarded-native-receipt',e);
  const start=async()=>{
    await install({events,on:(name,fn)=>handlers.set(name,fn)});
    handlers.get('session_start')({},ctx);
  };
  t.after(async()=>{
    await handlers.get('session_shutdown')?.();
    process.env=oldEnv;
    await rm(directory,{recursive:true,force:true});
  });
  await mkdir(tasks);await writeFile(nativeFile,JSON.stringify({...native,status:'pending'}));
  Object.assign(process.env,{BDI_OBSERVER_DIRECTORY:directory,BDI_TASK_DIRECTORY:tasks,BDI_PROJECT:'orchard'});
  delete process.env.BDI_OMO_PRIVATE_VERSION;
  const cacheName='admission-'+createHash('sha256').update(JSON.stringify([{project:'orchard',taskDirectory:tasks},parent])).digest('hex')+'.json';
  const cache=()=>json(join(directory,cacheName));
  const frame=(after=0)=>waitFor(async()=>{
    const name=(await readdir(directory)).find(n=>n.startsWith('frame-')&&n.endsWith('.json'));
    if(!name)return false;
    const value=await json(join(directory,name));return value.sequence>after&&value;
  },'no frame published after the wake');
  const original={bead,attempt,toolCall:toolCallId,task,parent,created,initialChild:null,invalid:false};
  const check=async(f,expected,message)=>{
    for(const [source,rows] of [['frame',f.admissions],['cache',(await cache()).admissions]]){
      assert.deepEqual(rows.map(({runEpoch,statusHint,...identity})=>identity),[expected],`${source}: ${message}`);
    }
  };
  t.mock.timers.enable({apis:['setTimeout','setInterval']});
  await start();t.mock.timers.tick(250);
  const empty=await frame();
  dedicated(receipt);
  const first=await frame(empty.sequence);
  await check(first,original,'first wake admits a task before child startup');

  await writeFile(nativeFile,JSON.stringify({...native,status:'running',child_session_id:'child-apple',notification:{run_epoch:1}}));
  handlers.get('tool_result')(receipt,ctx);t.mock.timers.tick(250);
  await check(await frame(first.sequence),original,'ordinary repeat after child startup must not rewrite initialChild');

  await handlers.get('session_shutdown')();await start();
  dedicated(receipt);
  const reloaded=await frame();
  await check(reloaded,original,'dedicated repeat after reload must keep the cached dispatch identity');

  dedicated(addReceipt('call-conflict'));
  await check(await frame(reloaded.sequence),{...original,invalid:true},'a different verified tool call must not replace the original');

  await handlers.get('session_shutdown')();await start();
  dedicated(receipt);
  await check(await frame(),{...original,invalid:true},'replaying the original receipt cannot undo revocation after reload');
});
