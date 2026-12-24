// Spec 065: ruido rosa por la salida de audio de este equipo (filtro de Paul
// Kellet). Devuelve como pararlo.

const SECONDS = 4;
/** Entra poco a poco: un golpe de ruido en una PA hace dano. */
const FADE_S = 0.8;

export function pinkNoise(levelDb: number): () => void {
  const context = new AudioContext();
  const buffer = context.createBuffer(1, context.sampleRate * SECONDS, context.sampleRate);
  const data = buffer.getChannelData(0);
  let [b0, b1, b2, b3, b4, b5, b6] = [0, 0, 0, 0, 0, 0, 0];
  for (let i = 0; i < data.length; i++) {
    const white = Math.random() * 2 - 1;
    b0 = 0.99886 * b0 + white * 0.0555179;
    b1 = 0.99332 * b1 + white * 0.0750759;
    b2 = 0.969 * b2 + white * 0.153852;
    b3 = 0.8665 * b3 + white * 0.3104856;
    b4 = 0.55 * b4 + white * 0.5329522;
    b5 = -0.7616 * b5 - white * 0.016898;
    data[i] = (b0 + b1 + b2 + b3 + b4 + b5 + b6 + white * 0.5362) * 0.11;
    b6 = white * 0.115926;
  }
  const source = context.createBufferSource();
  source.buffer = buffer;
  source.loop = true;
  const gain = context.createGain();
  gain.gain.setValueAtTime(0, context.currentTime);
  gain.gain.linearRampToValueAtTime(10 ** (levelDb / 20), context.currentTime + FADE_S);
  source.connect(gain).connect(context.destination);
  source.start();
  void context.resume();
  return () => {
    source.stop();
    void context.close();
  };
}
