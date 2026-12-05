const assert=require('node:assert/strict');
const path=require('node:path');
const fs=require('node:fs');
const {execFileSync}=require('node:child_process');
const {downloadWhisperModel,transcribe,toCaptions}=require('@remotion/install-whisper-cpp');
const version='1.7.6', model='tiny.en';
const dir=path.resolve('whisper');
const run=(cmd,args)=>execFileSync(cmd,args,{stdio:'inherit',timeout:600000});
(async()=>{
 try{
   run('git',['clone','--depth','1','--branch','v'+version,'https://github.com/ggml-org/whisper.cpp.git',dir]);
   const revision=execFileSync('git',['-C',dir,'rev-parse','HEAD'],{encoding:'utf8'}).trim();
   console.log('Whisper source revision',revision);
   assert.equal(revision,'a8d002cfd879315632a579e73f0148d06959de36');
   let cmake='cmake';
   try{execFileSync(cmake,['--version'],{stdio:'ignore'})}catch(e){
     if(e.code!=='ENOENT')throw e;
     assert.equal(process.arch,'x64');
     const file=path.resolve('cmake.tar.gz');
     run('curl',['--fail','--location','--max-time','120','--output',file,'https://github.com/Kitware/CMake/releases/download/v3.31.8/cmake-3.31.8-linux-x86_64.tar.gz']);
     const digest=execFileSync('sha256sum',[file],{encoding:'utf8'}).split(' ')[0];
     assert.equal(digest,'630615d8e98ac33eba7fbe472626dff5c899c85af3c024585ae109166a6909d0');
     run('tar',['-xzf',file,'-C',process.cwd()]);
     cmake=path.resolve('cmake-3.31.8-linux-x86_64/bin/cmake');
   }
   run(cmake,['--version']);
   run(cmake,['-S',dir,'-B',path.join(dir,'build'),'-DCMAKE_BUILD_TYPE=Release','-DWHISPER_BUILD_TESTS=OFF','-DGGML_NATIVE=OFF','-DGGML_CUDA=OFF']);
   run(cmake,['--build',path.join(dir,'build'),'--config','Release','--parallel','4','--target','whisper-cli']);
   const folder=path.resolve('models');fs.mkdirSync(folder);
   await downloadWhisperModel({model,folder,printOutput:false});
   for(const [file,digest] of [[path.join(folder,'ggml-'+model+'.bin'),'921e4cf8686fdd993dcd081a5da5b6c365bfde1162e72b08d75ac75289920b1f'],[path.join(dir,'samples/jfk.wav'),'59dfb9a4acb36fe2a2affc14bacbee2920ff435cb13cc314a08c13f66ba7860e']]){
     const actual=execFileSync('sha256sum',[file],{encoding:'utf8'}).split(' ')[0];
     assert.equal(actual,digest);console.log('ASR input SHA256',actual,path.basename(file));
   }
   const audio=path.resolve('speech.wav');
   run('ffmpeg',['-nostdin','-v','error','-y','-i',path.join(dir,'samples/jfk.wav'),'-ar','16000','-ac','1','-c:a','pcm_s16le',audio]);
   const transcript=await transcribe({inputPath:audio,whisperPath:dir,whisperCppVersion:version,model,modelFolder:folder,language:'en',tokenLevelTimestamps:true,printOutput:false,additionalArgs:['-t','4']});
   const {captions}=toCaptions({whisperCppOutput:transcript});
   const words=captions.map(c=>c.text).join('').toLowerCase().replace(/[^a-z ]/g,'').replace(/\s+/g,' ').trim();
   console.log('ASR observed:',words);
   assert(words.includes('your country')&&words.includes('fellow americans')&&words.includes('what you can do'));
   assert(captions.length>4);
   for(const c of captions){assert(Number.isFinite(c.startMs)&&Number.isFinite(c.endMs)&&c.startMs>=0&&c.endMs>=c.startMs&&c.endMs<=12000)}
   console.log('ADF_REMOTION_EFFECT_PASS=local-asr');
 }catch(e){console.error('ADF_REMOTION_EFFECT_FAIL=local-asr',e);process.exitCode=1}
})();
