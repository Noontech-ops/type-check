import init, { analyze_text } from './pkg/type_check.js';

const SAMPLE_TEXT = `Four score and seven years ago our fathers brought forth on this continent, a new nation, conceived in Liberty, and dedicated to the proposition that all men are created equal.

Now we are engaged in a great civil war, testing whether that nation, or any nation so conceived and so dedicated, can long endure. We are met on a great battle-field of that war. We have come to dedicate a portion of that field, as a final resting place for those who here gave their lives that that nation might live. It is altogether fitting and proper that we should do this.

But, in a larger sense, we can not dedicate, we can not consecrate, we can not hallow this ground. The brave men, living and dead, who struggled here, have consecrated it, far above our poor power to add or detract. The world will little note, nor long remember what we say here, but it can never forget what they did here.

It is for us the living, rather, to be dedicated here to the unfinished work which they who fought here have thus far so nobly advanced. It is rather for us to be here dedicated to the great task remaining before us, that from these honored dead we take increased devotion to that cause for which they gave the last full measure of devotion, that we here highly resolve that these dead shall not have died in vain, that this nation, under God, shall have a new birth of freedom, and that government of the people, by the people, for the people, shall not perish from the earth.`;

let wasmReady = false;
let debounceTimer = null;

const $ = id => document.getElementById(id);

async function main() {
  await init();
  wasmReady = true;
  $('wasmStatus').textContent = 'WASM Ready';
  $('wasmStatus').className = 'status-ready';

  $('textInput').addEventListener('input', () => {
    clearTimeout(debounceTimer);
    debounceTimer = setTimeout(runAnalysis, 300);
    updateCharCount();
  });

  $('sampleBtn').addEventListener('click', () => {
    $('textInput').value = SAMPLE_TEXT;
    updateCharCount();
    runAnalysis();
  });

  $('clearBtn').addEventListener('click', () => {
    $('textInput').value = '';
    updateCharCount();
    runAnalysis();
  });
}

function updateCharCount() {
  const len = $('textInput').value.length;
  $('charCount').textContent = `${len.toLocaleString()} character${len !== 1 ? 's' : ''}`;
}

function runAnalysis() {
  if (!wasmReady) return;
  const text = $('textInput').value;
  const json = analyze_text(text);
  const r = JSON.parse(json);
  render(r);
}

function gradeColor(grade) {
  if (grade <= 6) return '#4ade80';
  if (grade <= 10) return '#667eea';
  if (grade <= 14) return '#f0a030';
  return '#ef4444';
}

function fleschColor(score) {
  if (score >= 60) return '#4ade80';
  if (score >= 30) return '#f0a030';
  return '#ef4444';
}

function indicatorLevel(count, wordCount) {
  if (wordCount === 0) return { color: '#2a2a4a', label: '' };
  const ratio = count / wordCount * 100;
  if (ratio < 2) return { color: '#4ade80', label: 'Low' };
  if (ratio < 5) return { color: '#f0a030', label: 'Moderate' };
  return { color: '#ef4444', label: 'Heavy' };
}

function formatTime(seconds) {
  if (seconds < 60) return `${seconds}s`;
  const m = Math.floor(seconds / 60);
  const s = seconds % 60;
  return s > 0 ? `${m}m ${s}s` : `${m}m`;
}

function render(r) {
  // Grade badge
  if (r.word_count === 0) {
    $('gradeNumber').textContent = '—';
    $('gradeLabel').textContent = 'Enter text to analyze';
    $('readingLevel').textContent = '';
    $('gradeBadge').style.background = 'linear-gradient(135deg, #667eea, #764ba2)';
  } else {
    const avgGrade = ((r.flesch_kincaid_grade + r.gunning_fog + r.coleman_liau + r.ari) / 4);
    $('gradeNumber').textContent = avgGrade.toFixed(1);
    $('gradeLabel').textContent = r.grade_label;
    $('readingLevel').textContent = r.reading_level + ' Reading Level';
  }

  // Stats
  $('wordCount').textContent = r.word_count.toLocaleString();
  $('sentenceCount').textContent = r.sentence_count.toLocaleString();
  $('readingTime').textContent = formatTime(r.reading_time_seconds);

  // Readability scores
  setScoreBar('fleschBar', 'fleschValue', r.flesch_reading_ease, 100, true);
  setGradeBar('fkBar', 'fkValue', r.flesch_kincaid_grade);
  setGradeBar('fogBar', 'fogValue', r.gunning_fog);
  setGradeBar('clBar', 'clValue', r.coleman_liau);
  setGradeBar('ariBar', 'ariValue', r.ari);

  // Quality metrics
  const richPct = Math.round(r.vocabulary_richness * 100);
  $('vocabRichness').textContent = richPct + '%';
  $('vocabBar').style.width = richPct + '%';
  $('vocabBar').style.background = richPct > 60 ? '#4ade80' : richPct > 40 ? '#f0a030' : '#ef4444';

  const varPct = Math.round(r.sentence_variety * 100);
  $('sentenceVariety').textContent = varPct + '%';
  $('varietyBar').style.width = varPct + '%';
  $('varietyBar').style.background = varPct > 40 ? '#4ade80' : varPct > 20 ? '#f0a030' : '#ef4444';

  $('passiveCount').textContent = r.passive_voice_count;
  const pInd = indicatorLevel(r.passive_voice_count, r.sentence_count);
  $('passiveIndicator').style.background = pInd.color;

  $('adverbCount').textContent = r.adverb_count;
  const aInd = indicatorLevel(r.adverb_count, r.word_count);
  $('adverbIndicator').style.background = aInd.color;

  // Top words
  const tw = $('topWords');
  if (r.top_words.length === 0) {
    tw.innerHTML = '<span class="empty-state">No data yet</span>';
  } else {
    tw.innerHTML = r.top_words.map(([word, count]) =>
      `<span class="word-chip"><span class="word-text">${esc(word)}</span><span class="word-count">${count}</span></span>`
    ).join('');
  }

  // Sentence length chart
  const chart = $('sentenceChart');
  if (r.sentence_lengths.length === 0) {
    chart.innerHTML = '';
  } else {
    const maxLen = Math.max(...r.sentence_lengths, 1);
    chart.innerHTML = r.sentence_lengths.map(len => {
      const h = Math.max(4, (len / maxLen) * 56);
      return `<div class="chart-bar" style="height:${h}px" title="${len} words"></div>`;
    }).join('');
  }
}

function setScoreBar(barId, valId, score, max, isFleschEase) {
  const pct = Math.min(100, Math.max(0, (score / max) * 100));
  $(barId).style.width = pct + '%';
  $(barId).style.background = isFleschEase ? fleschColor(score) : gradeColor(score);
  $(valId).textContent = score > 0 ? score.toFixed(1) : '—';
}

function setGradeBar(barId, valId, grade) {
  const pct = Math.min(100, Math.max(0, (grade / 20) * 100));
  $(barId).style.width = pct + '%';
  $(barId).style.background = gradeColor(grade);
  $(valId).textContent = grade > 0 ? grade.toFixed(1) : '—';
}

function esc(s) {
  const d = document.createElement('div');
  d.textContent = s;
  return d.innerHTML;
}

main();
