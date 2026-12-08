// Independent bounded sample-stream oracle, not a runtime WCET proof.
// Run: node formal/resource-peak-oracle.mjs
function resourceAudit(){
 const values=[0n,1n,2n,3n,18446744073709551615n];let cases=0,permutationChecks=0,extensionChecks=0,mutants={lastOnly:0,strictLimit:0,firstOnly:0};
 const peak=s=>s.reduce((a,b)=>a>b?a:b);
 for(let length=1;length<=5;length++)for(let code=0;code<5**length;code++){
  let n=code,s=[];for(let i=0;i<length;i++){s.push(values[n%5]);n=Math.floor(n/5)}
  const p=peak(s);
  if(peak(s.slice().reverse())!==p||peak([...s,s[0]])!==p)throw Error("permutation/idempotence");
  permutationChecks+=2;
  for(const x of values){if(peak([...s,x])<p)throw Error("append monotonicity");extensionChecks++}
  for(const limit of values){
   const actual=p<=limit,oracle=s.every(x=>x<=limit);
   if(actual!==oracle)throw Error("peak admission mismatch");
   if((s.at(-1)<=limit)!==oracle)mutants.lastOnly++;
   if((p<limit)!==oracle)mutants.strictLimit++;
   if((s[0]<=limit)!==oracle)mutants.firstOnly++;
   cases++;
  }
 }
 if(Object.values(mutants).some(x=>x===0))throw Error("surviving mutant");
 return {cases,permutationChecks,extensionChecks,mutants};
}
console.log(JSON.stringify(resourceAudit()));
